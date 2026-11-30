pub mod app;
pub mod jobs;
pub mod security;
pub mod workers;

// Réexports temporaires de l'ADR 0036 (lots 1 et 2) : les anciens chemins restent valides le temps de la
// migration ; ils sont retirés au lot 9.
pub use app::{config, domain, error, instance, logs, mail, runtime_settings, telemetry, version};
pub use jobs::failure_flow as failure_flow_runner;
pub use jobs::leases::sweeper as lease_sweeper;
pub use jobs::retained;
pub use jobs::runner as job_runner;
pub use jobs::supervision;
pub use jobs::tool_run;
pub use repository::backup as database_backup;
pub use security::{
    account_admin, api_keys, auth, net_policy, opaque_token, password, password_reset, secrets,
    secrets::rotation as secret_rotation, web_session,
};
pub use workers::accounts as worker_accounts;
pub use workers::agent as worker;
pub use workers::central_client;
pub use workers::embedded as local_worker;
pub use workers::enrollment;
pub use workers::http as worker_http;
pub use workers::probe::hardware as hardware_probe;
pub use workers::probe::software as software_probe;
pub use workers::requests::broker as request_broker;
pub use workers::requests::filesystem_browser;
pub use workers::requests::script_trial;
pub use workers::sessions as worker_sessions;
pub use workers::settings as worker_settings;
pub use workers::view as worker_view;

#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
pub use security::confine;

pub mod ai;
pub mod api;
pub mod flows;
pub mod language;
pub mod library_scan;
pub mod live;
pub mod mcp;
pub mod media;
pub mod plugins;
pub mod repository;
pub mod source_publication;
pub mod source_publication_broker;
pub mod storage;
pub mod tools_cache;
pub mod worker_transfer;
