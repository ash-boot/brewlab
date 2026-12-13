//! Correspondances de vocabulaire et de quantités (spec §5.1).

use brew_core::{Count, Grams, Milliliters};
use brew_domain::model::import::normalize_name;
use brew_domain::model::recipe::{Amount, FermentableKind, HopForm, MiscKind, SaltOrAcid};

use crate::ImportError;
use crate::reader::Elem;

/// Retire le bruit binaire d'un changement d'unité : 0,0199 kg → 19,9 g exactement.
pub(crate) fn clean(v: f64) -> f64 {
    let r = (v * 1e9).round() / 1e9;
    if r.is_finite() { r } else { v }
}

/// Compare un mot du vocabulaire BeerXML : casse, espaces et tirets indifférents.
pub(crate) fn key(s: &str) -> String {
    normalize_name(s).replace(' ', "")
}

pub(crate) fn fermentable_kind(s: &str) -> Option<FermentableKind> {
    Some(match key(s).as_str() {
        "grain" => FermentableKind::Grain,
        "sugar" => FermentableKind::Sugar,
        "extract" => FermentableKind::Extract,
        "dryextract" => FermentableKind::DryExtract,
        "adjunct" => FermentableKind::Adjunct,
        _ => return None,
    })
}

pub(crate) fn hop_form(s: &str) -> Option<HopForm> {
    Some(match key(s).as_str() {
        "pellet" => HopForm::Pellet,
        "leaf" => HopForm::Leaf,
        "plug" => HopForm::Plug,
        "cryo" => HopForm::Cryo,
        "extract" => HopForm::Extract,
        _ => return None,
    })
}

/// Type d'un divers hors agent d'eau. `None` : non représenté, rangé dans `Other`.
pub(crate) fn misc_kind(s: &str) -> Option<MiscKind> {
    Some(match key(s).as_str() {
        "fining" => MiscKind::Fining,
        "nutrient" => MiscKind::Nutrient,
        "spice" | "herb" => MiscKind::Spice,
        "other" => MiscKind::Other,
        _ => return None,
    })
}

/// Reconnaît un sel ou un acide par son nom.
pub(crate) fn water_agent(name: &str) -> SaltOrAcid {
    let n = normalize_name(name);
    let has = |words: &[&str]| words.iter().any(|w| n.contains(w));
    if has(&["gypsum", "caso4", "calcium sulfate", "calcium sulphate"]) {
        SaltOrAcid::Gypsum
    } else if has(&["calcium chloride", "cacl2"]) {
        SaltOrAcid::CalciumChloride
    } else if has(&["epsom", "mgso4"]) {
        SaltOrAcid::EpsomSalt
    } else if has(&["baking soda", "nahco3", "sodium bicarbonate"]) {
        SaltOrAcid::BakingSoda
    } else if has(&["chalk", "caco3", "calcium carbonate"]) {
        SaltOrAcid::Chalk
    } else if has(&["table salt", "nacl", "sodium chloride"]) {
        SaltOrAcid::TableSalt
    } else if has(&["lactic acid"]) {
        SaltOrAcid::LacticAcid {
            concentration_pct: None,
        }
    } else if has(&["phosphoric acid"]) {
        SaltOrAcid::PhosphoricAcid {
            concentration_pct: None,
        }
    } else if has(&["acid malt", "acidulated malt"]) {
        SaltOrAcid::AcidMalt
    } else {
        SaltOrAcid::Unknown {
            name: name.to_owned(),
        }
    }
}

/// Quantité d'un divers ou d'une levure. `DISPLAY_AMOUNT` porte la vraie unité ; `AMOUNT` est
/// en kg ou en L, et vaut un nombre d'unités quand `DISPLAY_AMOUNT` le dit.
pub(crate) fn amount(e: &Elem<'_, '_>) -> Result<Option<Amount>, ImportError> {
    let is_weight = e.flag("AMOUNT_IS_WEIGHT")?.unwrap_or(false);
    let canonical = e.number("AMOUNT", &["kg", "l"])?;

    const DISPLAY: &str = "DISPLAY_AMOUNT";
    if let Some((v, unit)) = e.measure(DISPLAY)? {
        let mass = |g: f64| e.convert::<Grams>(DISPLAY, clean(g)).map(Amount::Mass);
        let volume = |ml: f64| {
            e.convert::<Milliliters>(DISPLAY, clean(ml))
                .map(Amount::Volume)
        };
        match unit.to_ascii_lowercase().as_str() {
            "mg" => return mass(v / 1000.0).map(Some),
            "g" => return mass(v).map(Some),
            "kg" => return mass(v * 1000.0).map(Some),
            "ml" => return volume(v).map(Some),
            "l" => return volume(v * 1000.0).map(Some),
            "item" | "items" | "pkg" | "each" => {
                return e
                    .convert::<Count>(DISPLAY, v)
                    .map(|c| Some(Amount::Count(c)));
            }
            // Unités de mesure usuelles : `AMOUNT` donne la même quantité en kg ou en L.
            "" | "oz" | "lb" | "tsp" | "tbsp" | "cup" | "cups" if canonical.is_some() => {}
            _ => {
                return Err(e.invalid(
                    DISPLAY,
                    &format!("{v} {unit}"),
                    format_args!("unité « {unit} » inconnue"),
                ));
            }
        }
    }
    canonical
        .map(|v| {
            let v = clean(v * 1000.0);
            if is_weight {
                e.convert("AMOUNT", v).map(Amount::Mass)
            } else {
                e.convert("AMOUNT", v).map(Amount::Volume)
            }
        })
        .transpose()
}
