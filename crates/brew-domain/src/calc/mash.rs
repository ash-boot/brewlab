//! Température de frappe, première infusion seulement (ADR-0017, §8).

use brew_core::Celsius;

use super::{Calc, CalcError, CalcParams, Quantity, mashed_mass, positive, required, unit};
use crate::model::recipe::RecipeContent;

/// Rapport des capacités thermiques grain / eau (Palmer).
const GRAIN_HEAT_RATIO: f64 = 0.41;
/// Capacité thermique de l'eau, J/(kg·K) ; 1 L d'eau pèse 1 kg.
const WATER_SPECIFIC_HEAT: f64 = 4186.0;
/// Température du grain quand la recette ne la donne pas.
const DEFAULT_GRAIN_TEMP: f64 = 20.0;
const WATER_BOILING_POINT: f64 = 100.0;

pub(super) fn strike(content: &RecipeContent, params: &CalcParams) -> Calc<Celsius> {
    let mash = &content.mash;
    let grain = mashed_mass(content)?;
    let water = required(mash.infuse_volume, Quantity::MashWater)?.value();
    let water = positive(water, Quantity::MashWater)?;
    let rest = required(mash.steps.first(), Quantity::MashStep)?
        .temp
        .value();
    let grain_temp = mash.grain_temp.map_or(DEFAULT_GRAIN_TEMP, Celsius::value);

    let grain_term = GRAIN_HEAT_RATIO * grain / water * (rest - grain_temp);
    let tun_term = params.mash_tun.map_or(0.0, |tun| {
        let tun_temp = tun.temp.map_or(grain_temp, Celsius::value);
        tun.mass.value() * tun.specific_heat.value() * (rest - tun_temp)
            / (water * WATER_SPECIFIC_HEAT)
    });
    let strike = rest + grain_term + tun_term;
    if strike > WATER_BOILING_POINT {
        return Err(CalcError::OutOfRange(Quantity::StrikeTemp));
    }
    unit(strike, Quantity::StrikeTemp)
}
