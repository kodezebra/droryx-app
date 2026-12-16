#![cfg_attr(windows, windows_subsystem = "windows")]

mod logging;

use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Default)]
struct Args {
    data_dir: Option<PathBuf>,
    port: Option<u16>,
    name: Option<String>,
    loopback_only: bool,
    check: bool,
}

fn parse_args() -> anyhow::Result<Args> {
    let mut args = Args::default();
    let mut iter = std::env::args().skip(1);
    while let Some(flag) = iter.next() {
        match flag.as_str() {
            "--data-dir" => {
                args.data_dir =
                    Some(PathBuf::from(iter.next().ok_or_else(|| {
                        anyhow::anyhow!("--data-dir needs a value")
                    })?));
            }
            "--port" => {
                let value = iter
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--port needs a value"))?;
                args.port = Some(value.parse()?);
            }
            "--name" => {
                args.name = Some(
                    iter.next()
                        .ok_or_else(|| anyhow::anyhow!("--name needs a value"))?,
                );
            }
            "--loopback-only" => args.loopback_only = true,
            // Accepted for forward compatibility (tray is a later
            // phase): this binary is headless by design.
            "--no-tray" => {}
            "--check" => args.check = true,
            "-h" | "--help" => {
                println!(
                    "Usage: droryx-host [--data-dir PATH] [--port N] [--name LABEL] [--loopback-only] [--check]"
                );
                println!("Normally started by the DrOryx app itself; the status page is at /ui.");
                std::process::exit(0);
            }
            other => anyhow::bail!("unknown argument: {other}"),
        }
    }
    Ok(args)
}

fn main() {
    // GUI-subsystem binary: no console on double-click. When launched
    // from a terminal, re-attach so --help/--check output still works.
    #[cfg(windows)]
    unsafe {
        let _ = windows_sys::Win32::System::Console::AttachConsole(u32::MAX);
    }
    std::process::exit(real_main());
}

fn real_main() -> i32 {
    match run() {
        Ok(code) => code,
        Err(error) => {
            let data_dir = std::env::args()
                .skip(1)
                .collect::<Vec<_>>()
                .windows(2)
                .find(|w| w[0] == "--data-dir")
                .map(|w| PathBuf::from(&w[1]))
                .unwrap_or_else(app_core::config::default_data_dir);
            eprintln!("droryx-host: {error:#}");
            eprintln!(
                "droryx-host: details saved to {}",
                logging::log_path(&data_dir).display()
            );
            #[cfg(windows)]
            {
                let description = format!(
                    "{error:#}\n\nDetails were saved to:\n{}",
                    logging::log_path(&data_dir).display()
                );
                rfd::MessageDialog::new()
                    .set_title("DrOryx server could not start")
                    .set_description(description)
                    .show();
            }
            1
        }
    }
}

fn run() -> anyhow::Result<i32> {
    let args = parse_args()?;
    let data_dir = args
        .data_dir
        .clone()
        .unwrap_or_else(app_core::config::default_data_dir);
    let _logging_guard = logging::init(&data_dir);

    let mut config = app_core::ProductConfig::droryx();
    if let Some(port) = args.port {
        config.lan.port = port;
    }
    let label = args
        .name
        .clone()
        .unwrap_or_else(lan_net::discovery::local_host_name);

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    if args.check {
        let ok = run_check(&rt, &config, &data_dir, args.loopback_only);
        return Ok(if ok { 0 } else { 1 });
    }

    rt.block_on(async move {
        // Single instance: a healthy DrOryx server on our port
        // means one is already running — attach/detach cleanly.
        if probe_existing(&config).await {
            println!("droryx-host: already running on port {}", config.lan.port);
            return Ok(0);
        }

        let (state, router) = app_core::host::build_host_with_mode(
            config.clone(),
            &data_dir,
            label.clone(),
            args.loopback_only,
        )?;
        let bind_addr = if args.loopback_only {
            format!("127.0.0.1:{}", config.lan.port)
                .parse()
                .expect("valid bind address")
        } else {
            config.bind_addr()
        };
        let listener = match tokio::net::TcpListener::bind(bind_addr).await {
            Ok(listener) => listener,
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                tracing::warn!(
                    "port {} already in use, using a free port: {e}",
                    bind_addr.port()
                );
                let fallback: std::net::SocketAddr = if args.loopback_only {
                    "127.0.0.1:0".parse().expect("valid bind address")
                } else {
                    "0.0.0.0:0".parse().expect("valid bind address")
                };
                tokio::net::TcpListener::bind(fallback).await?
            }
            Err(e) => {
                return Err(anyhow::anyhow!(
                    "Could not bind {bind_addr}: {e}. Is the app already running?"
                ));
            }
        };
        let actual = listener.local_addr()?;
        if let Ok(mut guard) = state.listen_addr.write() {
            *guard = Some(actual.to_string());
        }
        // The UI reads this to find a fallback port; stale content
        // is harmless because the UI always health-probes first.
        let _ = std::fs::write(data_dir.join("host-addr.txt"), format!("{actual}\n"));
        println!("droryx-host listening on {actual} (Ctrl+C to stop)");
        tracing::info!(
            "droryx-host listening on {actual} loopback_only={}",
            args.loopback_only
        );

        let advertiser = if args.loopback_only {
            None
        } else {
            let mut advertise_config = config.lan.clone();
            advertise_config.port = actual.port();
            match lan_net::discovery::advertise(&advertise_config, &state.host_id, &label) {
                Ok(advertiser) => Some(advertiser),
                Err(e) => {
                    tracing::warn!("mDNS unavailable, manual address still works: {e}");
                    None
                }
            }
        };

        let requested = state.shutdown_requested.clone();
        let shutdown = async move {
            loop {
                if requested.load(std::sync::atomic::Ordering::SeqCst) {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        };
        let result = lan_net::server::serve_on_with_shutdown(listener, router, shutdown).await;
        if let Some(advertiser) = &advertiser {
            advertiser.shutdown();
        }
        result.map_err(|e| anyhow::anyhow!("host server stopped: {e}"))?;
        Ok(0)
    })
}

async fn probe_existing(config: &app_core::ProductConfig) -> bool {
    let Ok(client) = lan_net::LanClient::new(format!("http://127.0.0.1:{}", config.lan.port))
    else {
        return false;
    };
    match tokio::time::timeout(Duration::from_secs(1), client.health()).await {
        Ok(Ok(info)) => info.app_id == config.lan.app_id,
        _ => false,
    }
}

fn run_check(
    rt: &tokio::runtime::Runtime,
    config: &app_core::ProductConfig,
    data_dir: &Path,
    loopback_only: bool,
) -> bool {
    let mut all_pass = true;
    let mut check = |name: &str, ok: bool, detail: String| {
        println!("[{}] {name}: {detail}", if ok { "PASS" } else { "FAIL" });
        tracing::info!(check = name, ok, detail = %detail, "diagnostic");
        if !ok {
            all_pass = false;
        }
    };

    println!("droryx-host {} diagnostic check", env!("CARGO_PKG_VERSION"));
    let dir_ok = std::fs::create_dir_all(data_dir).is_ok()
        && std::fs::write(data_dir.join(".check-write"), b"ok").is_ok();
    if dir_ok {
        let _ = std::fs::remove_file(data_dir.join(".check-write"));
    }
    check("data dir writable", dir_ok, data_dir.display().to_string());

    let addr: std::net::SocketAddr = if loopback_only {
        format!("127.0.0.1:{}", config.lan.port)
            .parse()
            .expect("valid bind address")
    } else {
        config.bind_addr()
    };
    match std::net::TcpListener::bind(addr) {
        Ok(_) => check("host port bind", true, addr.to_string()),
        Err(e) => {
            // Port taken on purpose (already-running host) is healthy:
            // confirm via the health probe before calling it a failure.
            let running = rt.block_on(async {
                let client = lan_net::LanClient::new(format!("http://127.0.0.1:{}", config.lan.port));
                match client {
                    Ok(client) => matches!(client.health().await, Ok(info) if info.app_id == config.lan.app_id),
                    Err(_) => false,
                }
            });
            check(
                "host port bind",
                running,
                if running {
                    format!("{addr}: already running (healthy)")
                } else {
                    format!("{addr}: {e} (port in use?)")
                },
            );
        }
    }
    all_pass
}
