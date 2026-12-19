//! Volumes d'eau et de moût (ADR-0017, §7).

use brew_core::Liters;

use super::{Calc, CalcParams, Quantity, mashed_mass, positive, post_boil, required, unit};
use crate::model::recipe::RecipeContent;

/// Part du volume chaud qui reste après refroidissement.
pub(super) fn cooling_ratio(params: &CalcParams) -> Calc<f64> {
    positive(
        1.0 - params.cooling_shrinkage.value() / 100.0,
        Quantity::CoolingShrinkage,
    )
}

pub(super) fn pre_boil(content: &RecipeContent, params: &CalcParams) -> Calc<Liters> {
    let hot = post_boil(content, params)? / cooling_ratio(params)?;
    let evaporation = required(params.evaporation, Quantity::Evaporation)?.value();
    unit(
        hot + evaporation * content.boil_time.value() / 60.0,
        Quantity::BoilVolume,
    )
}

/// Eau totale moins eau d'empâtage. Nul quand toute l'eau est à l'empâtage.
pub(super) fn sparge(
    content: &RecipeContent,
    params: &CalcParams,
    pre_boil: Liters,
) -> Calc<Liters> {
    let grain = mashed_mass(content)?;
    let absorption = required(params.grain_absorption, Quantity::GrainAbsorption)?.value();
    let dead_space = required(params.dead_space, Quantity::DeadSpace)?.value();
    let mash_water = required(content.mash.infuse_volume, Quantity::MashWater)?.value();
    let total = pre_boil.value() + absorption * grain + dead_space;
    let total = positive(total, Quantity::SpargeVolume)?;
    unit((total - mash_water).max(0.0), Quantity::SpargeVolume)
}
