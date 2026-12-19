//! Rendements et atténuation mesurés (ADR-0017, §4 et §9).

use brew_core::{Liters, Percent, Sg};

use super::{Calc, CalcError, Quantity, positive, potential_extract, unit};
use crate::model::recipe::RecipeContent;

/// Moût mesuré : volume et densité à 20 °C.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extract {
    pub volume: Liters,
    pub gravity: Sg,
}

impl Extract {
    /// Masse d'extrait en kg.
    fn kg(&self) -> f64 {
        self.volume.value() * self.gravity.value() * self.gravity.to_plato().value() / 100.0
    }
}

/// Rendement d'empâtage : moût mesuré avant ébullition, avant tout ajout de sucre.
pub fn mash_yield(measured: &Extract, content: &RecipeContent) -> Calc<Percent> {
    ratio(measured.kg(), content)
}

/// Rendement de brassage : moût mesuré en fermenteur, part des sucres ajoutés déduite. Se
/// compare à l'efficacité du profil d'équipement.
pub fn brewhouse_yield(
    measured: &Extract,
    content: &RecipeContent,
    trub_loss: Liters,
) -> Calc<Percent> {
    let (_, added) = potential_extract(content);
    let volume = positive(measured.volume.value(), Quantity::BatchVolume)?;
    let added_in_fermenter = added * volume / (volume + trub_loss.value());
    ratio(measured.kg() - added_in_fermenter, content)
}

fn ratio(extract_kg: f64, content: &RecipeContent) -> Calc<Percent> {
    let (mashed, _) = potential_extract(content);
    if mashed == 0.0 {
        return Err(CalcError::Missing(Quantity::Grain));
    }
    unit(extract_kg / mashed * 100.0, Quantity::Yield)
}

pub fn apparent_attenuation(og: Sg, fg: Sg) -> Calc<Percent> {
    let drop = og.value() - fg.value();
    let points = positive(og.value() - 1.0, Quantity::Gravity)?;
    // Une FG sous 1,000 donne plus de 100 % : réel pour une bière très sèche, borné à 100.
    unit((drop / points * 100.0).min(100.0), Quantity::Attenuation)
}
