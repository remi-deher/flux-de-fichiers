pub mod app;
pub mod security;

// Réexports temporaires de l'ADR 0036 (lot 1) : les anciens chemins restent valides le temps de la
// migration ; ils sont retirés au lot 9.
pub use app::{config, domain, error, instance, logs, mail, runtime_settings, telemetry, version};
pub use repository::backup as database_backup;
pub use security::{
    account_admin, api_keys, auth, net_policy, opaque_token, password, password_reset, secrets,
    secrets::rotation as secret_rotation, web_session,
};

#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
pub use security::confine;

pub mod ai;
pub mod api;
pub mod central_client;
pub mod enrollment;
pub mod failure_flow_runner;
pub mod filesystem_browser;
pub mod flows;
pub mod hardware_probe;
pub mod job_runner;
pub mod language;
pub mod lease_sweeper;
pub mod library_scan;
pub mod live;
pub mod local_worker;
pub mod mcp;
pub mod media;
pub mod plugins;
pub mod repository;
pub mod request_broker;
pub mod retained;
pub mod script_trial;
pub mod software_probe;
pub mod source_publication;
pub mod source_publication_broker;
pub mod storage;
pub mod supervision;
pub mod tool_run;
pub mod tools_cache;
pub mod worker;
pub mod worker_accounts;
pub mod worker_http;
pub mod worker_sessions;
pub mod worker_settings;
pub mod worker_transfer;
pub mod worker_view;
