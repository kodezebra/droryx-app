#!/usr/bin/env python3
"""Build docs/user-guide.pdf from docs/user-guide.md.

Renders the Markdown to styled HTML (GitHub-compatible heading anchors,
so the in-guide contents links work) and prints it to PDF with headless
Chrome. Requires: python3-markdown and google-chrome (or chromium).

Usage: python3 scripts/build-user-guide-pdf.py [output.pdf]
"""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import markdown

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "docs" / "user-guide.md"
DEFAULT_OUTPUT = ROOT / "docs" / "user-guide.pdf"

CSS = """
@page {
  size: A4;
  margin: 18mm 16mm 20mm 16mm;
  @bottom-center {
    content: "DrOryx User Guide  ·  page " counter(page) " of " counter(pages);
    font-family: "Noto Sans", "Liberation Sans", sans-serif;
    font-size: 8.5pt;
    color: #6b7280;
  }
}
* { box-sizing: border-box; }
body {
  font-family: "Noto Sans", "Liberation Sans", "DejaVu Sans",
    "Noto Sans Symbols 2", sans-serif;
  font-size: 10.5pt;
  line-height: 1.55;
  color: #1f2430;
  margin: 0;
}
h1 {
  font-size: 21pt;
  line-height: 1.25;
  color: #0e5a56;
  border-bottom: 2.5px solid #0e5a56;
  padding-bottom: 6px;
  margin: 28px 0 14px 0;
  break-after: avoid;
}
h1:not(:first-of-type) { break-before: page; }
body > h1:first-of-type {
  font-size: 30pt;
  text-align: center;
  border-bottom: none;
  margin: 42mm 0 10mm 0;
}
h2 {
  font-size: 15.5pt;
  line-height: 1.3;
  color: #0e5a56;
  margin: 26px 0 10px 0;
  break-after: avoid;
}
h3 {
  font-size: 12.5pt;
  line-height: 1.35;
  color: #14424f;
  margin: 20px 0 8px 0;
  break-after: avoid;
}
h4 {
  font-size: 11pt;
  margin: 16px 0 6px 0;
  break-after: avoid;
}
p { margin: 0 0 9px 0; }
ul, ol { margin: 0 0 10px 0; padding-left: 22px; }
li { margin-bottom: 3px; }
a { color: #0e5a56; text-decoration: none; }
strong { color: #111827; }
code {
  font-family: "DejaVu Sans Mono", monospace;
  font-size: 9.5pt;
  background: #eef2f2;
  padding: 0.5px 4px;
  border-radius: 3px;
}
blockquote {
  margin: 12px 0;
  padding: 8px 14px;
  border-left: 4px solid #d97706;
  background: #fdf6e9;
  break-inside: avoid;
}
blockquote p { margin: 0; }
table {
  width: 100%;
  border-collapse: collapse;
  font-size: 9.5pt;
  margin: 10px 0 16px 0;
}
th {
  background: #0e5a56;
  color: #ffffff;
  text-align: left;
  padding: 6px 8px;
  border: 1px solid #0e5a56;
}
td {
  padding: 5px 8px;
  border: 1px solid #cbd5d1;
  vertical-align: top;
}
tbody tr:nth-child(even) td { background: #f3f7f7; }
tr { break-inside: avoid; }
hr { border: none; border-top: 1px solid #d5dbdb; margin: 18px 0; }
"""


def github_slug(value: str, separator: str) -> str:
    """Heading anchor matching GitHub (and the guide's own contents links)."""
    lowered = value.lower()
    kept = "".join(c for c in lowered if c.isalnum() or c in " _-")
    return kept.replace(" ", separator)


def render_html(md_text: str) -> str:
    body = markdown.markdown(
        md_text,
        extensions=["tables", "toc"],
        extension_configs={"toc": {"slugify": github_slug, "toc_depth": 3}},
    )
    return (
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n"
        "<title>DrOryx User Guide</title>\n"
        f"<style>{CSS}</style>\n</head>\n<body>\n{body}\n</body>\n</html>\n"
    )


def build(output: Path) -> Path:
    chrome = shutil.which("google-chrome") or shutil.which("chromium")
    if not chrome:
        sys.exit("error: google-chrome or chromium not found on PATH")
    html = render_html(SOURCE.read_text(encoding="utf-8"))
    with tempfile.TemporaryDirectory(prefix="droryx-guide-") as tmp:
        html_path = Path(tmp) / "user-guide.html"
        html_path.write_text(html, encoding="utf-8")
        cmd = [
            chrome,
            "--headless=new",
            "--disable-gpu",
            "--no-sandbox",
            "--no-pdf-header-footer",
            f"--print-to-pdf={output}",
            html_path.as_uri(),
        ]
        result = subprocess.run(cmd, capture_output=True, text=True, timeout=300)
        if result.returncode != 0 or not output.exists():
            sys.exit(f"error: Chrome failed\n{result.stdout}\n{result.stderr}")
    return output


if __name__ == "__main__":
    dest = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_OUTPUT
    built = build(dest)
    print(f"Built {built} ({built.stat().st_size // 1024} KiB)")
