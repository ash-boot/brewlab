//! Règles métier pures, sans I/O : recettes, catalogue, lots, machine à états, plan,
//! calculs, suivi de fermentation, comparaison.
//!
//! Aucune fonction ne lit l'horloge, la base ou le réseau : l'instant courant et ce que sait
//! le serveur sont toujours passés en paramètre.
//!
//! Notes de conception : `docs/design/brew-domain-lot.md`, `docs/design/brew-domain-calc.md`.

pub mod batch;
pub mod calc;
pub mod ids;
pub mod model;
pub mod steps;
mod timestamp;

pub use timestamp::Timestamp;
