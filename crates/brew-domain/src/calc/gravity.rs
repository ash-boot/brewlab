//! OG, FG, alcool (ADR-0017, §4).

use brew_core::{Percent, Sg};

use super::{Calc, CalcParams, Quantity, positive, post_boil, potential_extract, required, unit};
use crate::model::recipe::RecipeContent;

/// Points de densité pour 1 kg d'extrait dans 1 L (46,21 ppg en L·pt/kg).
const POINTS_PER_KG_PER_L: f64 = 385.7;
/// Points de densité → alcool en % vol.
const ABV_FACTOR: f64 = 131.25;

/// Les grains subissent l'efficacité. Les sucres et extraits l'évitent et se diluent dans tout
/// le volume après ébullition.
pub(super) fn og(content: &RecipeContent, params: &CalcParams) -> Calc<Sg> {
    let fermenter = positive(content.batch_volume.value(), Quantity::BatchVolume)?;
    let efficiency = required(params.efficiency, Quantity::Efficiency)?.value() / 100.0;
    let (mashed, added) = potential_extract(content);
    let kg_per_l = mashed * efficiency / fermenter + added / post_boil(content, params)?;
    unit(
        1.0 + POINTS_PER_KG_PER_L * kg_per_l / 1000.0,
        Quantity::Gravity,
    )
}

/// Plusieurs levures : la plus atténuante fixe la fin de fermentation.
pub(super) fn fg(og: Sg, content: &RecipeContent) -> Calc<Sg> {
    let attenuation = content
        .yeasts
        .iter()
        .filter_map(|y| y.attenuation_pct)
        .map(Percent::value)
        .reduce(f64::max);
    let attenuation = required(attenuation, Quantity::Attenuation)? / 100.0;
    unit(
        1.0 + (og.value() - 1.0) * (1.0 - attenuation),
        Quantity::Gravity,
    )
}

pub(super) fn abv(og: Sg, fg: Sg) -> Calc<Percent> {
    unit((og.value() - fg.value()) * ABV_FACTOR, Quantity::Abv)
}
