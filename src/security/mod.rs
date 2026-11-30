//! Identité, secrets et accès (ADR 0036) : authentification, sessions, clés d'API, mots de passe,
//! secrets chiffrés et leur rotation, politique réseau sortante, confinement des processus externes.

pub mod account_admin;
pub mod api_keys;
pub mod auth;
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
pub mod confine;
pub mod net_policy;
pub mod opaque_token;
pub mod password;
pub mod password_reset;
pub mod secrets;
pub mod web_session;
