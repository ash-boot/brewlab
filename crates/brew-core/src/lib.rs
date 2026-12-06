//! Unités, conversions, détection de défaut de sonde.
//!
//! `no_std` par défaut : compilé aussi pour les firmwares. En phase 2 : PID, exécuteur de
//! programme et bornes de sécurité (`safety/`).
//!
//! Note de conception : `docs/design/brew-core-unites.md`.

#![cfg_attr(not(feature = "std"), no_std)]

pub mod units;

pub use units::{
    Bar, Celsius, Co2Volumes, Count, Days, Ebc, Fahrenheit, Grams, Ibu, JoulesPerKgKelvin,
    Kilograms, Liters, LitersPerHour, LitersPerKg, MgPerL, Milliliters, Minutes, Percent, Ph,
    Plato, Psi, Sg, Srm, UnitError, UsGallons,
};
