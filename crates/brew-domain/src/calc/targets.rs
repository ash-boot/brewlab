//! Valeurs déclarées face aux valeurs calculées (ADR-0017, §1 et §10).

use brew_core::{Ebc, Ibu, Percent, Sg};
use serde::{Deserialize, Serialize};

use super::ibu::Calibration;
use super::{CalcParams, RecipeCalc, gravity};
use crate::model::recipe::DeclaredTargets;

/// Seuils au-delà desquels un écart est signalé (spec §6).
const GRAVITY_THRESHOLD: f64 = 0.003;
const IBU_THRESHOLD: f64 = 0.15;
const COLOR_THRESHOLD: f64 = 0.20;
/// Un écart égal au seuil n'est pas signalé, malgré le bruit binaire.
const NOISE: f64 = 1e-9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetKind {
    Og,
    Fg,
    Ibu,
    Color,
}

/// Écart entre la valeur déclarée et la valeur calculée. Un signal, jamais un refus.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Gap {
    pub target: TargetKind,
    pub declared: f64,
    pub calculated: f64,
    /// L'écart dépasse le seuil de la spec.
    pub significant: bool,
}

/// Écarts des grandeurs connues des deux côtés.
pub fn gaps(declared: &DeclaredTargets, calc: &RecipeCalc) -> Vec<Gap> {
    let gap = |target, declared: Option<f64>, calculated: Option<f64>, relative, threshold| {
        let (declared, calculated) = (declared?, calculated?);
        let limit: f64 = if relative {
            threshold * declared
        } else {
            threshold
        };
        Some(Gap {
            target,
            declared,
            calculated,
            significant: (calculated - declared).abs() > limit + NOISE,
        })
    };
    [
        gap(
            TargetKind::Og,
            declared.og.map(Sg::value),
            calc.og.ok().map(Sg::value),
            false,
            GRAVITY_THRESHOLD,
        ),
        gap(
            TargetKind::Fg,
            declared.fg.map(Sg::value),
            calc.fg.ok().map(Sg::value),
            false,
            GRAVITY_THRESHOLD,
        ),
        gap(
            TargetKind::Ibu,
            declared.ibu.map(Ibu::value),
            calc.ibu.ok().map(|i| i.value.value()),
            true,
            IBU_THRESHOLD,
        ),
        gap(
            TargetKind::Color,
            declared.color.map(Ebc::value),
            calc.color.ok().map(Ebc::value),
            true,
            COLOR_THRESHOLD,
        ),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetSource {
    Declared,
    Calculated,
}

/// Cible du lot et sa provenance.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Target<T> {
    pub value: T,
    pub source: TargetSource,
}

/// Cibles qui pilotent le lot, figées à `start_brewday`. `None` : ni déclarée ni calculable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResolvedTargets {
    pub og: Option<Target<Sg>>,
    pub fg: Option<Target<Sg>>,
    pub abv: Option<Target<Percent>>,
    pub ibu: Option<Target<Ibu>>,
    /// Renseigné quand l'IBU est calculée.
    pub ibu_calibration: Option<Calibration>,
    pub color: Option<Target<Ebc>>,
    pub efficiency: Option<Target<Percent>>,
}

/// La valeur déclarée pilote ; la valeur calculée ne sert qu'à la remplacer (I15).
pub fn resolve(
    declared: &DeclaredTargets,
    calc: &RecipeCalc,
    params: &CalcParams,
) -> ResolvedTargets {
    fn pick<T>(declared: Option<T>, calculated: Option<T>) -> Option<Target<T>> {
        let target = |source| move |value| Target { value, source };
        declared
            .map(target(TargetSource::Declared))
            .or(calculated.map(target(TargetSource::Calculated)))
    }
    let og = pick(declared.og, calc.og.ok());
    let fg = pick(declared.fg, calc.fg.ok());
    // Calculé sur les cibles retenues, pour que les trois valeurs soient cohérentes.
    let abv = og
        .zip(fg)
        .and_then(|(og, fg)| gravity::abv(og.value, fg.value).ok());
    let ibu = pick(declared.ibu, calc.ibu.ok().map(|i| i.value));
    ResolvedTargets {
        og,
        fg,
        abv: pick(declared.abv, abv),
        ibu_calibration: ibu
            .filter(|t| t.source == TargetSource::Calculated)
            .and(calc.ibu.ok())
            .map(|i| i.calibration),
        ibu,
        color: pick(declared.color, calc.color.ok()),
        efficiency: pick(declared.efficiency, params.efficiency),
    }
}
