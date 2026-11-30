//! Socle du processus (ADR 0036) : configuration, erreurs, version, journaux, réglages à chaud,
//! entrée et rôle de l'instance, courriel.

pub mod config;
pub mod domain;
pub mod error;
pub mod instance;
pub mod logs;
pub mod mail;
pub mod runtime_settings;
pub mod telemetry;
pub mod version;
