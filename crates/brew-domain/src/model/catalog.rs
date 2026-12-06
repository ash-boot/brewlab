//! Catalogue d'ingrédients (spec §5.3). Les recettes en copient les propriétés : modifier le
//! catalogue ne change aucune recette (ADR-0014, règle 5).

use brew_core::{Celsius, Ebc, Percent};
use serde::{Deserialize, Serialize};

use super::recipe::{FermentableKind, HopForm};
use crate::ids::IngredientId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ingredient {
    pub id: IngredientId,
    pub name: String,
    pub properties: IngredientProperties,
    pub origin: IngredientOrigin,
    /// Un ingrédient référencé s'archive, il ne se supprime pas.
    pub archived: bool,
}

/// Propriétés de calcul, selon le type d'ingrédient.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum IngredientProperties {
    Fermentable {
        fermentable_kind: FermentableKind,
        color: Ebc,
        yield_pct: Percent,
    },
    Hop {
        alpha_pct: Percent,
        form: HopForm,
    },
    Yeast {
        attenuation_pct: Option<Percent>,
        min_temp: Option<Celsius>,
        max_temp: Option<Celsius>,
    },
    Misc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IngredientOrigin {
    Import,
    Manual,
}
