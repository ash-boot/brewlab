//! Recettes et versions (spec §4.1, ADR-0014).
//!
//! Le détail des lignes s'affinera en M2 au contact des fixtures d'import ; ce qui est fixé
//! ici : le cycle de vie des versions, la séparation contenu / cibles déclarées, les lignes
//! autoportantes et les quantités typées.

use brew_core::{
    Celsius, Co2Volumes, Count, Days, Ebc, Grams, Ibu, Kilograms, Liters, Milliliters, Minutes,
    Percent, Sg,
};
use serde::{Deserialize, Serialize};

use super::import::ImportWarning;
use super::water::WaterProfile;
use crate::Timestamp;
use crate::ids::{IngredientId, RecipeId, RecipeVersionId};

/// Version courante du format de [`RecipeContent`] (ADR-0014, règle 6). Toute évolution
/// incompatible l'incrémente et s'accompagne d'une migration de données.
pub const CONTENT_SCHEMA: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    pub id: RecipeId,
    pub name: String,
    /// Résultat de [`super::import::normalize_name`] : clé du rapprochement (I21).
    pub normalized_name: String,
    pub style: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VersionState {
    Draft,
    Published,
}

/// Version d'une recette. Seul un `Draft` se modifie ; `publish` est irréversible.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecipeVersion {
    id: RecipeVersionId,
    recipe_id: RecipeId,
    number: u32,
    state: VersionState,
    created_at: Timestamp,
    content: RecipeContent,
    declared: DeclaredTargets,
    origin: VersionOrigin,
}

/// Modification refusée sur une version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecipeError {
    /// La version est publiée, donc figée.
    VersionPublished,
}

impl RecipeError {
    /// Code stable, repris dans les erreurs de l'API (RFC 9457).
    pub const fn code(self) -> &'static str {
        match self {
            RecipeError::VersionPublished => "recipe.version_published",
        }
    }
}

impl core::fmt::Display for RecipeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            RecipeError::VersionPublished => "version publiée : elle ne se modifie plus",
        })
    }
}

impl std::error::Error for RecipeError {}

impl RecipeVersion {
    /// Nouvelle version. Un import crée directement une version publiée (spec §5.1).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: RecipeVersionId,
        recipe_id: RecipeId,
        number: u32,
        state: VersionState,
        created_at: Timestamp,
        content: RecipeContent,
        declared: DeclaredTargets,
        origin: VersionOrigin,
    ) -> Self {
        Self {
            id,
            recipe_id,
            number,
            state,
            created_at,
            content,
            declared,
            origin,
        }
    }

    pub fn id(&self) -> RecipeVersionId {
        self.id
    }
    pub fn recipe_id(&self) -> RecipeId {
        self.recipe_id
    }
    pub fn number(&self) -> u32 {
        self.number
    }
    pub fn state(&self) -> VersionState {
        self.state
    }
    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }
    pub fn content(&self) -> &RecipeContent {
        &self.content
    }
    pub fn declared(&self) -> &DeclaredTargets {
        &self.declared
    }
    pub fn origin(&self) -> &VersionOrigin {
        &self.origin
    }

    pub fn content_mut(&mut self) -> Result<&mut RecipeContent, RecipeError> {
        self.ensure_draft()?;
        Ok(&mut self.content)
    }

    pub fn declared_mut(&mut self) -> Result<&mut DeclaredTargets, RecipeError> {
        self.ensure_draft()?;
        Ok(&mut self.declared)
    }

    /// Fige la version. Irréversible.
    pub fn publish(&mut self) -> Result<(), RecipeError> {
        self.ensure_draft()?;
        self.state = VersionState::Published;
        Ok(())
    }

    fn ensure_draft(&self) -> Result<(), RecipeError> {
        match self.state {
            VersionState::Draft => Ok(()),
            VersionState::Published => Err(RecipeError::VersionPublished),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum VersionOrigin {
    Import(ImportOrigin),
    Manual,
    CopyOf { version_id: RecipeVersionId },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportOrigin {
    pub format: ImportFormat,
    pub raw: String,
    pub sha256: String,
    /// Fichier BeerJSON apparié au BeerXML Brewfather (I2).
    pub raw_complement: Option<String>,
    pub sha256_complement: Option<String>,
    pub source_tool: SourceTool,
    pub parser_version: String,
    pub warnings: Vec<ImportWarning>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportFormat {
    BeerXml,
    BeerJson,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceTool {
    Brewfather,
    Generic,
}

/// Cibles déclarées par la recette : elles pilotent le lot (I15). Les valeurs calculées
/// (spec §6) ne sont jamais stockées.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DeclaredTargets {
    pub og: Option<Sg>,
    pub fg: Option<Sg>,
    pub abv: Option<Percent>,
    pub ibu: Option<Ibu>,
    pub color: Option<Ebc>,
    pub efficiency: Option<Percent>,
}

/// Contenu d'une version : la recette elle-même, stockée en JSON (ADR-0014, règle 6).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecipeContent {
    pub schema: u32,
    /// Volume visé en fermenteur.
    pub batch_volume: Liters,
    pub boil_time: Minutes,
    pub fermentables: Vec<FermentableLine>,
    pub hops: Vec<HopLine>,
    pub yeasts: Vec<YeastLine>,
    pub miscs: Vec<MiscLine>,
    pub source_water: Option<WaterProfile>,
    pub mash: Mash,
    pub fermentation_steps: Vec<FermentationStep>,
    pub carbonation: Option<Co2Volumes>,
    /// Notes libres de la recette.
    pub notes: Option<String>,
}

/// Ligne autoportante : propriétés de calcul copiées, référence au catalogue facultative.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FermentableLine {
    pub name: String,
    pub ingredient_ref: Option<IngredientId>,
    pub kind: FermentableKind,
    pub amount: Kilograms,
    pub color: Ebc,
    /// Rendement en extrait, en % de la masse.
    pub yield_pct: Percent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FermentableKind {
    Grain,
    Extract,
    DryExtract,
    Sugar,
    Adjunct,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HopLine {
    pub name: String,
    pub ingredient_ref: Option<IngredientId>,
    pub amount: Grams,
    pub alpha_pct: Percent,
    pub form: HopForm,
    #[serde(rename = "use")]
    pub use_: HopUse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HopForm {
    Pellet,
    Leaf,
    Plug,
    Cryo,
    Extract,
}

/// Usage d'un houblon ; la sémantique de la source est conservée (spec §4.1).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum HopUse {
    Boil {
        time: Minutes,
    },
    FirstWort,
    /// Température absente : saisie au démarrage du lot, jamais devinée.
    Hopstand {
        time: Minutes,
        temp: Option<Celsius>,
    },
    DryHop {
        timing: DryHopTiming,
    },
}

/// Moment d'un dry hop, en jours. Converti en date à la matérialisation du plan (spec §7.2).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "days")]
pub enum DryHopTiming {
    /// Jour d'ajout compté depuis l'ensemencement (Brewfather, I3).
    DayOfAddition(Days),
    /// Durée de contact avant la fin de la primaire (BeerXML générique).
    ContactTime(Days),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct YeastLine {
    pub name: String,
    pub ingredient_ref: Option<IngredientId>,
    pub amount: Option<Amount>,
    pub attenuation_pct: Option<Percent>,
    /// Cible d'ensemencement (`YEAST/MIN_TEMPERATURE`) ; absente → aucune.
    pub pitch_temp: Option<Celsius>,
    pub max_temp: Option<Celsius>,
}

/// Quantité d'un ingrédient divers : l'unité fait partie de la valeur.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "unit", content = "value")]
pub enum Amount {
    Mass(Grams),
    Volume(Milliliters),
    /// Nombre d'unités (comprimés, sachets) ; fractionnaire possible (Whirlfloc 0,5).
    Count(Count),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MiscLine {
    pub name: String,
    pub ingredient_ref: Option<IngredientId>,
    pub kind: MiscKind,
    pub amount: Amount,
    #[serde(rename = "use")]
    pub use_: MiscUse,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum MiscKind {
    WaterAgent { agent: SaltOrAcid },
    Fining,
    Nutrient,
    Spice,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum SaltOrAcid {
    Gypsum,
    CalciumChloride,
    EpsomSalt,
    BakingSoda,
    Chalk,
    TableSalt,
    LacticAcid {
        concentration_pct: Option<Percent>,
    },
    PhosphoricAcid {
        concentration_pct: Option<Percent>,
    },
    AcidMalt,
    /// Agent non reconnu : conservé, avec un avertissement à l'import.
    Unknown {
        name: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum MiscUse {
    Mash,
    Sparge,
    FirstWort,
    Boil { time: Minutes },
    Flameout,
    Hopstand,
    Primary,
    Secondary,
    Bottling,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mash {
    pub steps: Vec<MashStep>,
    /// Volume d'empâtage déclaré (`MASH_STEP[0]/INFUSE_AMOUNT`).
    pub infuse_volume: Option<Liters>,
    /// Température de frappe déclarée.
    pub strike_temp: Option<Celsius>,
    /// Température du grain (`MASH/GRAIN_TEMP`) ; absente → 20 °C dans le calcul.
    pub grain_temp: Option<Celsius>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MashStep {
    pub name: String,
    pub temp: Celsius,
    pub time: Minutes,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FermentationStep {
    pub name: String,
    pub temp: Celsius,
    pub duration: Days,
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use uuid::Uuid;

    pub(crate) fn sample_content() -> RecipeContent {
        RecipeContent {
            schema: CONTENT_SCHEMA,
            batch_volume: Liters::new(20.0).unwrap(),
            boil_time: Minutes::new(60.0).unwrap(),
            fermentables: vec![],
            hops: vec![HopLine {
                name: "Citra".into(),
                ingredient_ref: None,
                amount: Grams::new(50.0).unwrap(),
                alpha_pct: Percent::new(12.0).unwrap(),
                form: HopForm::Pellet,
                use_: HopUse::DryHop {
                    timing: DryHopTiming::DayOfAddition(Days::new(4.0).unwrap()),
                },
            }],
            yeasts: vec![],
            miscs: vec![MiscLine {
                name: "Whirlfloc".into(),
                ingredient_ref: None,
                kind: MiscKind::Fining,
                amount: Amount::Count(Count::new(0.5).unwrap()),
                use_: MiscUse::Boil {
                    time: Minutes::new(15.0).unwrap(),
                },
            }],
            source_water: None,
            mash: Mash {
                steps: vec![],
                infuse_volume: None,
                strike_temp: None,
                grain_temp: None,
            },
            fermentation_steps: vec![],
            carbonation: None,
            notes: None,
        }
    }

    fn version(state: VersionState) -> RecipeVersion {
        RecipeVersion::new(
            RecipeVersionId::from_uuid(Uuid::from_u128(1)),
            RecipeId::from_uuid(Uuid::from_u128(2)),
            1,
            state,
            Timestamp::from_unix_millis(0).unwrap(),
            sample_content(),
            DeclaredTargets::default(),
            VersionOrigin::Manual,
        )
    }

    #[test]
    fn une_version_publiee_refuse_toute_modification() {
        let mut v = version(VersionState::Published);
        assert_eq!(v.content_mut().err(), Some(RecipeError::VersionPublished));
        assert_eq!(v.declared_mut().err(), Some(RecipeError::VersionPublished));
        assert_eq!(v.publish(), Err(RecipeError::VersionPublished));
    }

    #[test]
    fn un_brouillon_se_modifie_puis_se_fige() {
        let mut v = version(VersionState::Draft);
        v.content_mut().unwrap().boil_time = Minutes::new(90.0).unwrap();
        v.publish().unwrap();
        assert_eq!(v.state(), VersionState::Published);
        assert!(v.content_mut().is_err());
    }

    #[test]
    fn contenu_json_aller_retour() {
        let c = sample_content();
        let json = serde_json::to_string(&c).unwrap();
        assert_eq!(serde_json::from_str::<RecipeContent>(&json).unwrap(), c);
    }
}
