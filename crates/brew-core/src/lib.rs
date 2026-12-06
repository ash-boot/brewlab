//! Unités, conversions, détection de défaut de sonde.
//!
//! `no_std` par défaut : compilé aussi pour les firmwares. En phase 2 : PID, exécuteur de
//! programme et bornes de sécurité (`safety/`).

#![cfg_attr(not(feature = "std"), no_std)]
