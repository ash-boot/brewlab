//! Profils d'eau (spec §4.1). Saisis et tracés, sans calcul en phase 1 (I28).

use brew_core::{MgPerL, Ph};
use serde::{Deserialize, Serialize};

use crate::Timestamp;
use crate::ids::WaterProfileId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WaterProfile {
    /// Absent pour un profil copié dans une recette ou un lot.
    pub id: Option<WaterProfileId>,
    pub name: String,
    pub ions: Ions,
    pub ph: Option<Ph>,
    pub measured_at: Option<Timestamp>,
    pub origin: WaterOrigin,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Ions {
    pub ca: MgPerL,
    pub mg: MgPerL,
    pub na: MgPerL,
    pub cl: MgPerL,
    pub so4: MgPerL,
    pub hco3: MgPerL,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaterOrigin {
    BeerJson,
    Analysis,
    Manual,
}
