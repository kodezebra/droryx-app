//! App users: first-admin bootstrap, login/lockout/sessions,
//! admin resets with forced change, deactivation guards, and
//! credential hashing. Service-level (in-memory), no HTTP.

use app_core::domain::staff::StaffInput;
use app_core::domain::users::CreateUserInput;
use app_core::host;
use app_core::{AppState, ProductConfig};
const ACTOR: &str = "test-device";

fn state() -> AppState {
    host::build_state_in_memory(ProductConfig::droryx())
}

fn admin_input(username: &str, password: &str) -> CreateUserInput {
    CreateUserInput {
        staff_id: None,
        username: username.into(),
        credential: password.into(),
        role: "ADMIN".into(),
    }
}

fn bootstrap(state: &AppState) -> app_core::domain::users::AppUser {
    state
        .clinic
        .users
        .bootstrap_admin(admin_input("owner", "ownerpass1"))
        .unwrap()
}

#[test]
fn bootstrap_once_then_login_and_lockout() {
    let state = state();
    assert!(state.clinic.users.needs_setup().unwrap());
    let admin = bootstrap(&state);
    assert!(!state.clinic.users.needs_setup().unwrap());
    // Bootstrap is one-time.
    assert!(state
        .clinic
        .users
        .bootstrap_admin(admin_input("second", "secondpass1"))
        .is_err());

    // Password policy + wrong password.
    assert!(state.clinic.users.login("owner", "wrongpass").is_err());
    let login = state.clinic.users.login("owner", "ownerpass1").unwrap();
    assert_eq!(login.user.user_id, admin.id);
    assert!(!login.user.must_change);
    assert!(state.clinic.users.validate_session(&login.token).is_ok());
    state.clinic.users.logout(&login.token).unwrap();
    assert!(state.clinic.users.validate_session(&login.token).is_err());

    // Stored credential is an argon2 hash, never the password.
    let db = state.db.lock().unwrap();
    let hash: String = db
        .query_row(
            "SELECT credential_hash FROM app_users WHERE username = 'owner'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(hash.starts_with("$argon2"), "unexpected hash: {hash}");
    assert!(!hash.contains("ownerpass1"));
    drop(db);

    // Five wrong PINs lock the account for a while.
    let staff = state
        .clinic
        .staff
        .create(
            StaffInput {
                full_name: "Jane Nurse".into(),
                job_title: "Nurse".into(),
                ..Default::default()
            },
            ACTOR,
            None,
        )
        .unwrap();
    _ = admin;
    let jane = state
        .clinic
        .users
        .create_user(
            "setup",
            CreateUserInput {
                staff_id: Some(staff.id),
                username: "jane".into(),
                credential: "123456".into(),
                role: "NURSE".into(),
            },
        )
        .unwrap();
    assert_eq!(jane.credential_kind, "PIN");
    assert!(jane.must_change);
    // Duplicate staff link and duplicate username rejected.
    assert!(state
        .clinic
        .users
        .create_user(
            "setup",
            CreateUserInput {
                staff_id: Some(staff.id),
                username: "jane2".into(),
                credential: "654321".into(),
                role: "NURSE".into(),
            },
        )
        .is_err());
    assert!(state
        .clinic
        .users
        .create_user(
            "setup",
            CreateUserInput {
                staff_id: None,
                username: "JANE".into(),
                credential: "654321".into(),
                role: "NURSE".into(),
            },
        )
        .is_err());
    for _ in 0..5 {
        assert!(state.clinic.users.login("jane", "000000").is_err());
    }
    let locked = state.clinic.users.login("jane", "123456").unwrap_err();
    assert!(locked.to_string().contains("locked"), "{locked}");
}

#[test]
fn admin_reset_forces_change_and_revokes_sessions() {
    let state = state();
    let admin = bootstrap(&state);
    let actor = admin.id.to_string();
    let cook = state
        .clinic
        .users
        .create_user(
            &actor,
            CreateUserInput {
                staff_id: None,
                username: "cook1".into(),
                credential: "111111".into(),
                role: "NONE".into(),
            },
        )
        .unwrap();
    let session = state.clinic.users.login("cook1", "111111").unwrap();
    // Forced first-login change clears the flag and kills other sessions.
    let changed = state
        .clinic
        .users
        .change_own_credential(&session.token, "111111", "222222")
        .unwrap();
    assert!(!changed.must_change);
    assert!(state.clinic.users.validate_session(&session.token).is_ok());

    // Password-kind account cannot be given a PIN-length password.
    assert!(state
        .clinic
        .users
        .create_user(
            &actor,
            CreateUserInput {
                staff_id: None,
                username: "cashier".into(),
                credential: "123456".into(),
                role: "BILLING".into(),
            },
        )
        .is_err());

    // Admin reset: old session dies, must_change set, new PIN works.
    state
        .clinic
        .users
        .reset_credential(&actor, cook.id, "333333")
        .unwrap();
    assert!(state.clinic.users.validate_session(&session.token).is_err());
    let relogin = state.clinic.users.login("cook1", "333333").unwrap();
    assert!(relogin.user.must_change);
    assert_eq!(relogin.user.role, "NONE");
}

#[test]
fn deactivation_guards() {
    let state = state();
    let admin = bootstrap(&state);
    let actor = admin.id.to_string();
    // Cannot deactivate yourself or the last active admin (same account here).
    assert!(state
        .clinic
        .users
        .set_active(&actor, admin.id, false)
        .is_err());
    // A second admin can be deactivated; login then fails and sessions die.
    let second = state
        .clinic
        .users
        .create_user(&actor, admin_input("support", "supportpass1"))
        .unwrap();
    let session = state.clinic.users.login("support", "supportpass1").unwrap();
    state
        .clinic
        .users
        .set_active(&actor, second.id, false)
        .unwrap();
    assert!(state.clinic.users.validate_session(&session.token).is_err());
    assert!(state.clinic.users.login("support", "supportpass1").is_err());
    // Reactivation restores login.
    state
        .clinic
        .users
        .set_active(&actor, second.id, true)
        .unwrap();
    assert!(state.clinic.users.login("support", "supportpass1").is_ok());
}
