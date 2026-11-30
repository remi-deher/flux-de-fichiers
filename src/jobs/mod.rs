//! Tâches, baux et exécution (ADR 0036) : exécuteur de tâches, balayage des baux, flux d'échec,
//! fichiers retenus, supervision des processus et exécution d'outils.

pub mod failure_flow;
pub mod leases;
pub mod retained;
pub mod runner;
pub mod supervision;
pub mod tool_run;
