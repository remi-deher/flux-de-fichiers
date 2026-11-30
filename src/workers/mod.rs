//! Tout ce qui concerne un worker (ADR 0036) : enrôlement, comptes, sessions, port HTTP, client du
//! central, boucle du worker distant (`agent`), worker intégré (`embedded`), sondes et demandes
//! confiées à un worker.

pub mod accounts;
pub mod agent;
pub mod central_client;
pub mod embedded;
pub mod enrollment;
pub mod http;
pub mod probe;
pub mod requests;
pub mod sessions;
pub mod settings;
pub mod view;
