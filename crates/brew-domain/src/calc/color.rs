//! Couleur par la formule de Morey (ADR-0017, §5).

use brew_core::{Ebc, Srm};

use super::{Calc, CalcParams, Quantity, post_boil, unit};
use crate::model::recipe::RecipeContent;

/// lb/gal US pour 1 kg/L.
const LB_PER_GAL: f64 = 8.3454;

pub(super) fn morey(content: &RecipeContent, params: &CalcParams) -> Calc<Ebc> {
    // Le °L du grain est assimilé au SRM.
    let kg_lovibond: f64 = content
        .fermentables
        .iter()
        .map(|f| f.amount.value() * f.color.to_srm().value())
        .sum();
    let mcu = LB_PER_GAL * kg_lovibond / post_boil(content, params)?;
    unit::<Srm>(1.4922 * mcu.powf(0.6859), Quantity::Color).map(Srm::to_ebc)
}
