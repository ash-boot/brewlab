//! Lot (spec §4.3) : le lot, son plan, ses mesures et ses notes. Le cycle de vie est dans
//! [`lifecycle`].

pub mod lifecycle;

use brew_core::{Bar, Celsius, Kilograms, Liters, Minutes, Ph, Sg};
use serde::{Deserialize, Serialize};

use crate::Timestamp;
use crate::calc::targets::ResolvedTargets;
use crate::ids::{
    BatchId, CalibrationId, EquipmentProfileId, MeasurementId, NoteId, RecipeVersionId, SensorId,
    StepId, VesselId,
};
use crate::model::equipment::EquipmentProfile;
use crate::model::recipe::{Amount, RecipeContent};
use crate::model::water::WaterProfile;
use lifecycle::Lifecycle;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Batch {
    pub id: BatchId,
    pub name: String,
    /// Toujours une version `published` (ADR-0014, règle 7).
    pub recipe_version_id: RecipeVersionId,
    pub equipment_profile_id: Option<EquipmentProfileId>,
    pub fermenter_id: Option<VesselId>,
    /// Statut et dates ; ne change que par [`lifecycle::decide`].
    pub lifecycle: Lifecycle,
    /// Copies figées à `start_brewday`.
    pub recipe_snapshot: Option<RecipeContent>,
    pub equipment_snapshot: Option<EquipmentProfile>,
    pub water_snapshot: Option<WaterProfile>,
    /// Cibles du lot et leur provenance (ADR-0017, §1).
    pub targets_snapshot: Option<ResolvedTargets>,
    pub software: Option<SoftwareVersions>,
}

/// Versions logicielles qui ont mesuré le lot (ADR-0004, décision 7).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoftwareVersions {
    pub server_version: String,
    pub firmware: Vec<FirmwareVersion>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FirmwareVersion {
    pub device_id: String,
    pub version: String,
    pub commit: String,
    pub protocol: u32,
}

/// Groupe d'étapes du plan (spec §7.2), dans l'ordre d'affichage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepGroup {
    Water,
    Mash,
    PreBoil,
    Boil,
    Hopstand,
    PostBoil,
    Fermentation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepKind {
    /// Profil d'eau source ou ajout d'un minéral.
    Water,
    MashRest,
    Sparge,
    FirstWort,
    BoilStart,
    Hopstand,
    Addition,
    Chill,
    /// « Ensemencement » : sa coche date `pitched_at` (spec §7.1).
    Pitch,
    /// Mesure nécessaire à la comparaison (spec §7.2).
    Measure(MeasurementKind),
    DryHop,
    FermentationChange,
    Other,
}

/// Étape du plan : `planned` vient de la recette et ne change jamais ; `actual` est saisi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlannedStep {
    pub id: StepId,
    pub batch_id: BatchId,
    pub parent_id: Option<StepId>,
    pub group: StepGroup,
    pub kind: StepKind,
    pub order: u32,
    pub label: String,
    pub planned: StepTargets,
    pub actual: StepActuals,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StepTargets {
    pub duration: Option<Minutes>,
    pub temp: Option<Celsius>,
    pub ingredient: Option<String>,
    pub amount: Option<Amount>,
}

/// Valeurs réelles (I13) : une substitution d'ingrédient se saisit ici, la recette ne change
/// pas.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StepActuals {
    pub duration: Option<Minutes>,
    pub temp: Option<Celsius>,
    pub ingredient: Option<String>,
    pub amount: Option<Amount>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeasurementKind {
    Gravity,
    Temperature,
    Ph,
    Pressure,
    Volume,
    Mass,
}

/// Valeur d'une mesure : son type suit le genre de mesure.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "value")]
pub enum MeasurementValue {
    Gravity(Sg),
    Temperature(Celsius),
    Ph(Ph),
    Pressure(Bar),
    Volume(Liters),
    Mass(Kilograms),
}

impl MeasurementValue {
    pub const fn kind(&self) -> MeasurementKind {
        match self {
            MeasurementValue::Gravity(_) => MeasurementKind::Gravity,
            MeasurementValue::Temperature(_) => MeasurementKind::Temperature,
            MeasurementValue::Ph(_) => MeasurementKind::Ph,
            MeasurementValue::Pressure(_) => MeasurementKind::Pressure,
            MeasurementValue::Volume(_) => MeasurementKind::Volume,
            MeasurementValue::Mass(_) => MeasurementKind::Mass,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeasurementSource {
    Manual,
    Hydrometer,
    Refractometer,
    ISpindel,
    Sensor,
}

/// Rattachement d'une mesure ou d'une note à une étape ou à un groupe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "id")]
pub enum Attachment {
    Step(StepId),
    Phase(StepGroup),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Measurement {
    pub id: MeasurementId,
    pub batch_id: BatchId,
    pub value: MeasurementValue,
    pub measured_at: Timestamp,
    pub source: MeasurementSource,
    pub sensor_id: Option<SensorId>,
    pub calibration_id: Option<CalibrationId>,
    pub attachment: Option<Attachment>,
    /// Suppression logique seulement (spec §4.3).
    pub deleted_at: Option<Timestamp>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteKind {
    General,
    /// Note de dégustation, texte libre (spec §4.3).
    Tasting,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: NoteId,
    pub batch_id: BatchId,
    pub kind: NoteKind,
    pub attachment: Option<Attachment>,
    pub occurred_at: Timestamp,
    pub content: String,
}
