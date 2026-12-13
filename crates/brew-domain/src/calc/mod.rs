//! Calculs de recette (spec §6, ADR-0017).
//!
//! Fonctions pures, compilées aussi en wasm. Chaque calcul réussit ou échoue seul : une donnée
//! absente donne une [`CalcError`], jamais une valeur inventée ni un `NaN`.
//!
//! Note de conception : `docs/design/brew-domain-calc.md`.

mod color;
mod efficiency;
mod gravity;
mod ibu;
mod mash;
pub mod targets;
mod water;

use core::fmt;

use brew_core::{
    Celsius, Ebc, JoulesPerKgKelvin, Kilograms, Liters, LitersPerHour, LitersPerKg, Percent, Sg,
    UnitError,
};
use serde::{Serialize, Serializer};

use crate::model::equipment::EquipmentProfile;
use crate::model::recipe::{FermentableKind, FermentableLine, RecipeContent};

pub use efficiency::{Extract, apparent_attenuation, brewhouse_yield, mash_yield};
pub use ibu::{Calibration, IbuEstimate};

/// Grandeur en cause dans une [`CalcError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Quantity {
    BatchVolume,
    BoilVolume,
    Efficiency,
    Evaporation,
    DeadSpace,
    GrainAbsorption,
    CoolingShrinkage,
    Grain,
    Attenuation,
    MashWater,
    MashStep,
    Gravity,
    Abv,
    Color,
    Ibu,
    SpargeVolume,
    StrikeTemp,
    Yield,
}

impl Quantity {
    const fn label(self) -> &'static str {
        match self {
            Quantity::BatchVolume => "volume en fermenteur",
            Quantity::BoilVolume => "volume avant ébullition",
            Quantity::Efficiency => "efficacité",
            Quantity::Evaporation => "évaporation",
            Quantity::DeadSpace => "volume mort",
            Quantity::GrainAbsorption => "absorption du grain",
            Quantity::CoolingShrinkage => "contraction",
            Quantity::Grain => "grain",
            Quantity::Attenuation => "atténuation",
            Quantity::MashWater => "eau d'empâtage",
            Quantity::MashStep => "palier d'empâtage",
            Quantity::Gravity => "densité",
            Quantity::Abv => "alcool",
            Quantity::Color => "couleur",
            Quantity::Ibu => "amertume",
            Quantity::SpargeVolume => "volume de rinçage",
            Quantity::StrikeTemp => "température de frappe",
            Quantity::Yield => "rendement",
        }
    }
}

/// Calcul impossible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcError {
    /// Donnée nécessaire absente.
    Missing(Quantity),
    /// Donnée ou résultat hors du domaine physique.
    OutOfRange(Quantity),
}

impl CalcError {
    /// Code stable, repris par l'API et l'interface.
    pub const fn code(self) -> &'static str {
        match self {
            CalcError::Missing(_) => "calc.missing",
            CalcError::OutOfRange(_) => "calc.out_of_range",
        }
    }

    pub const fn quantity(self) -> Quantity {
        match self {
            CalcError::Missing(q) | CalcError::OutOfRange(q) => q,
        }
    }
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::Missing(q) => write!(f, "donnée absente : {}", q.label()),
            CalcError::OutOfRange(q) => write!(f, "valeur impossible : {}", q.label()),
        }
    }
}

impl std::error::Error for CalcError {}

type Calc<T> = Result<T, CalcError>;

/// Cuve d'empâtage, pour la correction de la frappe.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MashTun {
    pub mass: Kilograms,
    pub specific_heat: JoulesPerKgKelvin,
    /// Température avant l'eau ; absente → celle du grain.
    pub temp: Option<Celsius>,
}

/// Paramètres d'installation. `None` : inconnu, les calculs qui en dépendent échouent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalcParams {
    pub efficiency: Option<Percent>,
    pub trub_loss: Liters,
    pub evaporation: Option<LitersPerHour>,
    /// Volume avant ébullition déclaré par un fichier importé. Utilisé pour l'IBU seulement
    /// quand il ne peut pas être calculé.
    pub boil_volume: Option<Liters>,
    pub dead_space: Option<Liters>,
    pub grain_absorption: Option<LitersPerKg>,
    pub cooling_shrinkage: Percent,
    pub mash_tun: Option<MashTun>,
}

impl From<&EquipmentProfile> for CalcParams {
    fn from(e: &EquipmentProfile) -> Self {
        Self {
            efficiency: Some(e.efficiency_pct),
            trub_loss: e.trub_loss,
            evaporation: Some(e.evaporation),
            boil_volume: None,
            dead_space: Some(e.dead_space),
            grain_absorption: Some(e.grain_absorption),
            cooling_shrinkage: e.cooling_shrinkage,
            mash_tun: Some(MashTun {
                mass: e.mash_tun_mass,
                specific_heat: e.mash_tun_specific_heat,
                temp: None,
            }),
        }
    }
}

/// Valeurs calculées d'une recette.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RecipeCalc {
    #[serde(serialize_with = "outcome")]
    pub og: Calc<Sg>,
    #[serde(serialize_with = "outcome")]
    pub fg: Calc<Sg>,
    #[serde(serialize_with = "outcome")]
    pub abv: Calc<Percent>,
    #[serde(serialize_with = "outcome")]
    pub color: Calc<Ebc>,
    #[serde(serialize_with = "outcome")]
    pub ibu: Calc<IbuEstimate>,
    #[serde(serialize_with = "outcome")]
    pub pre_boil_volume: Calc<Liters>,
    #[serde(serialize_with = "outcome")]
    pub sparge_volume: Calc<Liters>,
    #[serde(serialize_with = "outcome")]
    pub strike_temp: Calc<Celsius>,
}

/// Calcule tout ce que permettent la recette et les paramètres.
pub fn recipe(content: &RecipeContent, params: &CalcParams) -> RecipeCalc {
    let og = gravity::og(content, params);
    let fg = og.and_then(|og| gravity::fg(og, content));
    let pre_boil_volume = water::pre_boil(content, params);
    RecipeCalc {
        og,
        fg,
        abv: og.and_then(|og| gravity::abv(og, fg?)),
        color: color::morey(content, params),
        ibu: og.and_then(|og| ibu::estimate(content, params, og, pre_boil_volume)),
        pre_boil_volume,
        sparge_volume: pre_boil_volume.and_then(|v| water::sparge(content, params, v)),
        strike_temp: mash::strike(content, params),
    }
}

/// Valeur seule, ou `{ "error", "quantity" }`.
fn outcome<T: Serialize, S: Serializer>(r: &Calc<T>, s: S) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Failure {
        error: &'static str,
        quantity: Quantity,
    }
    match r {
        Ok(v) => v.serialize(s),
        Err(e) => Failure {
            error: e.code(),
            quantity: e.quantity(),
        }
        .serialize(s),
    }
}

/// Valeur dans son type d'unité ; hors domaine ou non finie → [`CalcError::OutOfRange`].
fn unit<T: TryFrom<f64, Error = UnitError>>(v: f64, q: Quantity) -> Calc<T> {
    T::try_from(v).map_err(|_| CalcError::OutOfRange(q))
}

/// Valeur strictement positive, utilisable comme diviseur.
fn positive(v: f64, q: Quantity) -> Calc<f64> {
    if v.is_finite() && v > 0.0 {
        Ok(v)
    } else {
        Err(CalcError::OutOfRange(q))
    }
}

fn required<T>(v: Option<T>, q: Quantity) -> Calc<T> {
    v.ok_or(CalcError::Missing(q))
}

/// Fermentable qui passe par l'empâtage, donc soumis à l'efficacité (ADR-0017, §4).
const fn is_mashed(kind: FermentableKind) -> bool {
    match kind {
        FermentableKind::Grain | FermentableKind::Adjunct => true,
        FermentableKind::Sugar | FermentableKind::Extract | FermentableKind::DryExtract => false,
    }
}

/// Extrait potentiel en kg : `(empâté, ajouté ensuite)`.
fn potential_extract(content: &RecipeContent) -> (f64, f64) {
    let kg = |f: &FermentableLine| f.amount.value() * f.yield_pct.value() / 100.0;
    let sum = |mashed: bool| {
        content
            .fermentables
            .iter()
            .filter(|f| is_mashed(f.kind) == mashed)
            .map(kg)
            .sum()
    };
    (sum(true), sum(false))
}

/// Masse empâtée en kg, non nulle.
fn mashed_mass(content: &RecipeContent) -> Calc<f64> {
    let kg: f64 = content
        .fermentables
        .iter()
        .filter(|f| is_mashed(f.kind))
        .map(|f| f.amount.value())
        .sum();
    if kg == 0.0 {
        return Err(CalcError::Missing(Quantity::Grain));
    }
    positive(kg, Quantity::Grain)
}

/// Volume après ébullition, à froid : fermenteur + trub.
fn post_boil(content: &RecipeContent, params: &CalcParams) -> Calc<f64> {
    let v = positive(content.batch_volume.value(), Quantity::BatchVolume)?;
    positive(v + params.trub_loss.value(), Quantity::BatchVolume)
}
