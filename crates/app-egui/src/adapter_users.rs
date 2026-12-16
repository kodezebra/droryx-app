//! Auth/user halves of `ClinicAdapter`. Login/status/bootstrap are
//! device-authenticated only; everything else rides the session
//! header (remote) or the service directly (local).

use super::adapter::ClinicAdapter;
use app_core::api::users::{
    ActiveInput, AuthStatus, ChangeCredentialInput, LoginInput, ResetCredentialInput,
};
use app_core::domain::users::{AppUser, CreateUserInput, CurrentUser, LoginResult, PublicUser};
use tokio::runtime::Runtime;
use uuid::Uuid;

impl ClinicAdapter {
    pub fn auth_status(&self, rt: &Runtime) -> Result<AuthStatus, String> {
        match self {
            Self::Local(s) => Ok(AuthStatus {
                needs_setup: s.users.needs_setup().map_err(|e| e.to_string())?,
            }),
            Self::Remote(c) => rt
                .block_on(c.get_json("/api/v1/auth/status"))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn auth_users(&self, rt: &Runtime) -> Result<Vec<PublicUser>, String> {
        match self {
            Self::Local(s) => s.users.list_public_users().map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json("/api/v1/auth/users"))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn login(
        &self,
        rt: &Runtime,
        username: &str,
        credential: &str,
    ) -> Result<LoginResult, String> {
        match self {
            Self::Local(s) => s
                .users
                .login(username, credential)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => {
                let input = LoginInput {
                    username: username.to_string(),
                    credential: credential.to_string(),
                };
                rt.block_on(c.post_json("/api/v1/auth/login", &input, None))
                    .map_err(|e| e.to_string())
            }
        }
    }

    pub fn bootstrap_admin(&self, rt: &Runtime, input: CreateUserInput) -> Result<AppUser, String> {
        match self {
            Self::Local(s) => s.users.bootstrap_admin(input).map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json("/api/v1/auth/bootstrap-admin", &input, None))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn logout(&self, rt: &Runtime, token: &str) -> Result<(), String> {
        match self {
            Self::Local(s) => s.users.logout(token).map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json::<serde_json::Value, _>("/api/v1/auth/logout", &(), None))
                .map(|_| ())
                .map_err(|e| e.to_string()),
        }
    }

    pub fn change_credential(
        &self,
        rt: &Runtime,
        token: &str,
        current: &str,
        new_credential: &str,
    ) -> Result<CurrentUser, String> {
        match self {
            Self::Local(s) => s
                .users
                .change_own_credential(token, current, new_credential)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => {
                let input = ChangeCredentialInput {
                    current: current.to_string(),
                    new_credential: new_credential.to_string(),
                };
                rt.block_on(c.post_json("/api/v1/auth/change-credential", &input, None))
                    .map_err(|e| e.to_string())
            }
        }
    }

    pub fn list_users(&self, rt: &Runtime) -> Result<Vec<AppUser>, String> {
        match self {
            Self::Local(s) => s.users.list_users().map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.get_json("/api/v1/users"))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn create_user(
        &self,
        rt: &Runtime,
        actor: &str,
        input: CreateUserInput,
    ) -> Result<AppUser, String> {
        match self {
            Self::Local(s) => s.users.create_user(actor, input).map_err(|e| e.to_string()),
            Self::Remote(c) => rt
                .block_on(c.post_json("/api/v1/users", &input, None))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn reset_user_credential(
        &self,
        rt: &Runtime,
        actor: &str,
        id: Uuid,
        credential: &str,
    ) -> Result<AppUser, String> {
        match self {
            Self::Local(s) => s
                .users
                .reset_credential(actor, id, credential)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => {
                let input = ResetCredentialInput {
                    credential: credential.to_string(),
                };
                rt.block_on(c.post_json(&format!("/api/v1/users/{id}/credential"), &input, None))
                    .map_err(|e| e.to_string())
            }
        }
    }

    pub fn set_user_active(
        &self,
        rt: &Runtime,
        actor: &str,
        id: Uuid,
        active: bool,
    ) -> Result<AppUser, String> {
        match self {
            Self::Local(s) => s
                .users
                .set_active(actor, id, active)
                .map_err(|e| e.to_string()),
            Self::Remote(c) => {
                let input = ActiveInput { active };
                rt.block_on(c.post_json(&format!("/api/v1/users/{id}/active"), &input, None))
                    .map_err(|e| e.to_string())
            }
        }
    }
}
