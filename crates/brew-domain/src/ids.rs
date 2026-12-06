//! Identifiants : un newtype par entité autour d'un UUID (v7, créé par le client, spec §0).
//! Deux identifiants d'entités différentes ne sont jamais interchangeables.

use core::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! id {
    ($($(#[$doc:meta])* $name:ident),+ $(,)?) => {$(
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Uuid);

        impl $name {
            pub const fn from_uuid(uuid: Uuid) -> Self {
                Self(uuid)
            }

            pub const fn as_uuid(&self) -> &Uuid {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }
    )+};
}

id!(
    RecipeId,
    RecipeVersionId,
    IngredientId,
    WaterProfileId,
    EquipmentProfileId,
    VesselId,
    SensorId,
    CalibrationId,
    BatchId,
    StepId,
    StepEventId,
    MeasurementId,
    NoteId,
);
