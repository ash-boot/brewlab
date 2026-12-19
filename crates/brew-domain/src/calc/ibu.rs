//! Amertume : Tinseth, hopstand ralenti par la température (ADR-0017, §6).

use brew_core::{Celsius, Ibu, Liters, Sg};
use serde::{Deserialize, Serialize};

use super::water::cooling_ratio;
use super::{Calc, CalcParams, Quantity, positive, post_boil, unit};
use crate::model::recipe::{HopForm, HopUse, RecipeContent};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Calibration {
    Calibrated,
    /// Modèle provisoire, pas encore comparé aux relevés demandés par l'ADR-0017.
    Uncalibrated,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct IbuEstimate {
    pub value: Ibu,
    pub calibration: Calibration,
}

/// Constantes que la calibration fixera.
struct IbuModel {
    /// Majoration des pellets par rapport aux cônes.
    pellet_factor: f64,
    /// Énergie d'activation de l'isomérisation, J/mol (Malowicki, 2005).
    activation_energy: f64,
    /// Température d'un hopstand qui n'en déclare pas, °C. Jamais écrite dans la recette.
    default_hopstand_temp: f64,
    calibration: Calibration,
}

const MODEL: IbuModel = IbuModel {
    pellet_factor: 1.10,
    activation_energy: 98_600.0,
    default_hopstand_temp: 80.0,
    calibration: Calibration::Uncalibrated,
};

/// Vitesse d'extraction de Tinseth à l'ébullition, par minute.
const BOIL_RATE: f64 = 0.04;
const GAS_CONSTANT: f64 = 8.314;
const ZERO_CELSIUS_K: f64 = 273.15;
const BOILING_K: f64 = 100.0 + ZERO_CELSIUS_K;

impl IbuModel {
    /// Vitesse relative à celle de l'ébullition : 1 à 100 °C, moins en dessous.
    fn relative_rate(&self, temp_c: f64) -> f64 {
        // Au zéro absolu l'exposant tend vers −∞ et la vitesse vers 0.
        let kelvin = temp_c + ZERO_CELSIUS_K;
        if kelvin <= 0.0 {
            return 0.0;
        }
        (-self.activation_energy / GAS_CONSTANT * (1.0 / kelvin - 1.0 / BOILING_K))
            .exp()
            .min(1.0)
    }

    fn form_factor(&self, form: HopForm) -> f64 {
        match form {
            HopForm::Pellet => self.pellet_factor,
            HopForm::Leaf | HopForm::Plug | HopForm::Cryo | HopForm::Extract => 1.0,
        }
    }
}

/// Part des acides alpha isomérisée (Tinseth).
fn utilization(gravity: f64, minutes: f64, relative_rate: f64) -> f64 {
    let bigness = 1.65 * 0.000_125_f64.powf(gravity - 1.0);
    bigness * (1.0 - (-BOIL_RATE * relative_rate * minutes).exp()) / 4.15
}

pub(super) fn estimate(
    content: &RecipeContent,
    params: &CalcParams,
    og: Sg,
    pre_boil: Calc<Liters>,
) -> Calc<IbuEstimate> {
    let volume = positive(content.batch_volume.value(), Quantity::BatchVolume)?;
    let gravity = pre_boil_gravity(content, params, og, pre_boil)?;
    let boil_time = content.boil_time.value();

    let total: f64 = content
        .hops
        .iter()
        .map(|h| {
            let (minutes, rate) = match h.use_ {
                HopUse::Boil { time } => (time.value(), 1.0),
                HopUse::FirstWort => (boil_time, 1.0),
                HopUse::Hopstand { time, temp } => {
                    let temp = temp.map_or(MODEL.default_hopstand_temp, Celsius::value);
                    (time.value(), MODEL.relative_rate(temp))
                }
                HopUse::DryHop { .. } => return 0.0,
            };
            // g × % × 10 = mg d'acides alpha.
            h.amount.value() * h.alpha_pct.value() * 10.0 / volume
                * utilization(gravity, minutes, rate)
                * MODEL.form_factor(h.form)
        })
        .sum();
    Ok(IbuEstimate {
        value: unit(total, Quantity::Ibu)?,
        calibration: MODEL.calibration,
    })
}

/// Densité avant ébullition, à froid. Volume calculé, sinon déclaré, sinon OG.
fn pre_boil_gravity(
    content: &RecipeContent,
    params: &CalcParams,
    og: Sg,
    pre_boil: Calc<Liters>,
) -> Calc<f64> {
    let Some(hot) = pre_boil.ok().or(params.boil_volume) else {
        return Ok(og.value());
    };
    let cold = hot.value() * cooling_ratio(params)?;
    // Un volume déclaré plus petit que le volume final est incohérent : l'OG fait alors borne.
    let dilution = (post_boil(content, params)? / positive(cold, Quantity::BoilVolume)?).min(1.0);
    Ok(1.0 + (og.value() - 1.0) * dilution)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vitesse_relative_de_malowicki() {
        for (t, k) in [(100.0, 1.0), (90.0, 0.417), (80.0, 0.165), (70.0, 0.062)] {
            assert!((MODEL.relative_rate(t) - k).abs() < 1e-3, "{t} °C");
        }
        assert_eq!(MODEL.relative_rate(-273.15), 0.0);
    }

    #[test]
    fn utilisation_de_tinseth() {
        // Table de Tinseth : 60 min à 1,050 → 0,231 ; 15 min à 1,050 → 0,114.
        assert!((utilization(1.050, 60.0, 1.0) - 0.231).abs() < 1e-3);
        assert!((utilization(1.050, 15.0, 1.0) - 0.114).abs() < 1e-3);
    }
}
