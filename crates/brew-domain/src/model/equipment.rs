//! Profil d'équipement (spec §4.2). Modifiable ; le lot en garde une copie à
//! `start_brewday` (ADR-0014, règle 7).

use brew_core::{JoulesPerKgKelvin, Kilograms, Liters, LitersPerHour, LitersPerKg, Percent};
use serde::{Deserialize, Serialize};

use crate::ids::EquipmentProfileId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EquipmentProfile {
    pub id: EquipmentProfileId,
    pub name: String,
    /// Incrémentée à chaque modification.
    pub version: u32,
    /// Rendement de brassage prévu, en %.
    pub efficiency_pct: Percent,
    pub evaporation: LitersPerHour,
    pub trub_loss: Liters,
    pub dead_space: Liters,
    pub grain_absorption: LitersPerKg,
    /// Contraction du moût entre l'ébullition et 20 °C.
    #[serde(default = "default_cooling_shrinkage")]
    pub cooling_shrinkage: Percent,
    pub mash_tun_mass: Kilograms,
    /// Capacité thermique massique de la cuve d'empâtage.
    pub mash_tun_specific_heat: JoulesPerKgKelvin,
}

/// 4 % : valeur retrouvée sur les exports Brewfather (ADR-0017).
pub fn default_cooling_shrinkage() -> Percent {
    Percent::new(4.0).expect("4 % est un pourcentage valide")
}
