//! BeerJSON Brewfather, complément du BeerXML : seuls les champs utiles sont lus.

use brew_core::{MgPerL, UnitError};
use brew_domain::model::recipe::FermentationStep;
use brew_domain::model::water::{Ions, WaterOrigin, WaterProfile};
use serde::Deserialize;

use crate::ImportError;

#[derive(Deserialize)]
struct File {
    beerjson: Root,
}

#[derive(Deserialize)]
struct Root {
    #[serde(default)]
    recipes: Vec<JsonRecipe>,
}

/// Valeur et unité, forme commune à tout BeerJSON.
#[derive(Debug, Clone, Deserialize)]
struct Quantity {
    unit: String,
    value: f64,
}

#[derive(Deserialize)]
struct JsonRecipe {
    name: String,
    ingredients: Ingredients,
    fermentation: Option<Fermentation>,
    original_gravity: Option<Quantity>,
    final_gravity: Option<Quantity>,
    alcohol_by_volume: Option<Quantity>,
}

#[derive(Deserialize)]
struct Ingredients {
    #[serde(default)]
    fermentable_additions: Vec<Fermentable>,
    #[serde(default)]
    hop_additions: Vec<Hop>,
    #[serde(default)]
    culture_additions: Vec<Culture>,
    #[serde(default)]
    water_additions: Vec<Water>,
}

#[derive(Deserialize)]
struct Fermentable {
    name: String,
    amount: Quantity,
}

#[derive(Deserialize)]
struct Hop {
    name: String,
    alpha_acid: Quantity,
    amount: Quantity,
}

#[derive(Deserialize)]
struct Culture {
    name: String,
}

#[derive(Deserialize)]
struct Water {
    name: String,
    calcium: Option<Quantity>,
    magnesium: Option<Quantity>,
    sodium: Option<Quantity>,
    chloride: Option<Quantity>,
    sulfate: Option<Quantity>,
    bicarbonate: Option<Quantity>,
}

#[derive(Deserialize)]
struct Fermentation {
    #[serde(default)]
    fermentation_steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    name: String,
    step_time: Option<Quantity>,
    start_temperature: Option<Quantity>,
}

/// Ce que l'appariement utilise d'une recette BeerJSON.
pub(crate) struct Complement {
    pub name: String,
    /// Nom et masse en kg.
    pub fermentables: Vec<(String, f64)>,
    /// Nom, masse en g, alpha en %.
    pub hops: Vec<(String, f64, f64)>,
    pub yeasts: Vec<String>,
    pub og: Option<f64>,
    pub fg: Option<f64>,
    pub abv: Option<f64>,
    pub source_water: Option<WaterProfile>,
    pub fermentation_steps: Vec<FermentationStep>,
}

pub(crate) fn parse(text: &str) -> Result<Vec<Complement>, ImportError> {
    let file: File = serde_json::from_str(text).map_err(|e| ImportError::Malformed {
        detail: format!("BeerJSON : {e}"),
    })?;
    if file.beerjson.recipes.is_empty() {
        return Err(ImportError::NoRecipe);
    }
    file.beerjson
        .recipes
        .into_iter()
        .enumerate()
        .map(|(i, r)| complement(&format!("recipes[{i}]"), r))
        .collect()
}

fn complement(path: &str, r: JsonRecipe) -> Result<Complement, ImportError> {
    let at = |field: &str| format!("{path}/{field}");
    let value = |q: &Option<Quantity>, field: &str, unit: &[(&str, f64)]| {
        q.as_ref().map(|q| scaled(q, &at(field), unit)).transpose()
    };
    const SG: &[(&str, f64)] = &[("sg", 1.0)];
    const PERCENT: &[(&str, f64)] = &[("%", 1.0)];

    Ok(Complement {
        fermentables: r
            .ingredients
            .fermentable_additions
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let p = at(&format!("fermentable_additions[{i}]/amount"));
                Ok((
                    f.name.clone(),
                    scaled(&f.amount, &p, &[("kg", 1.0), ("g", 0.001)])?,
                ))
            })
            .collect::<Result<_, ImportError>>()?,
        hops: r
            .ingredients
            .hop_additions
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let p = at(&format!("hop_additions[{i}]"));
                Ok((
                    h.name.clone(),
                    scaled(
                        &h.amount,
                        &format!("{p}/amount"),
                        &[("g", 1.0), ("kg", 1000.0)],
                    )?,
                    scaled(&h.alpha_acid, &format!("{p}/alpha_acid"), PERCENT)?,
                ))
            })
            .collect::<Result<_, ImportError>>()?,
        yeasts: r
            .ingredients
            .culture_additions
            .iter()
            .map(|c| c.name.clone())
            .collect(),
        og: value(&r.original_gravity, "original_gravity", SG)?,
        fg: value(&r.final_gravity, "final_gravity", SG)?,
        abv: value(&r.alcohol_by_volume, "alcohol_by_volume", PERCENT)?,
        source_water: r
            .ingredients
            .water_additions
            .first()
            .map(|w| water(&at("water_additions[0]"), w))
            .transpose()?,
        fermentation_steps: r
            .fermentation
            .map(|f| f.fermentation_steps)
            .unwrap_or_default()
            .into_iter()
            .enumerate()
            .map(|(i, s)| step(&at(&format!("fermentation_steps[{i}]")), s))
            .collect::<Result<_, _>>()?,
        name: r.name,
    })
}

fn water(path: &str, w: &Water) -> Result<WaterProfile, ImportError> {
    let ion = |q: &Option<Quantity>, field: &str| -> Result<MgPerL, ImportError> {
        let p = format!("{path}/{field}");
        let q = q
            .as_ref()
            .ok_or_else(|| ImportError::MissingField { path: p.clone() })?;
        // Dans l'eau, 1 ppm vaut 1 mg/L.
        unit(scaled(q, &p, &[("ppm", 1.0), ("mg/l", 1.0)])?, &p)
    };
    Ok(WaterProfile {
        id: None,
        name: w.name.clone(),
        ions: Ions {
            ca: ion(&w.calcium, "calcium")?,
            mg: ion(&w.magnesium, "magnesium")?,
            na: ion(&w.sodium, "sodium")?,
            cl: ion(&w.chloride, "chloride")?,
            so4: ion(&w.sulfate, "sulfate")?,
            hco3: ion(&w.bicarbonate, "bicarbonate")?,
        },
        ph: None,
        measured_at: None,
        origin: WaterOrigin::BeerJson,
    })
}

fn step(path: &str, s: Step) -> Result<FermentationStep, ImportError> {
    let required = |q: Option<Quantity>, field: &str, units: &[(&str, f64)]| {
        let p = format!("{path}/{field}");
        match q {
            Some(q) => scaled(&q, &p, units).map(|v| (v, p)),
            None => Err(ImportError::MissingField { path: p }),
        }
    };
    let (temp, temp_path) = required(s.start_temperature, "start_temperature", &[("c", 1.0)])?;
    let (days, days_path) = required(
        s.step_time,
        "step_time",
        &[("day", 1.0), ("hr", 1.0 / 24.0)],
    )?;
    Ok(FermentationStep {
        name: s.name,
        temp: unit(temp, &temp_path)?,
        duration: unit(days, &days_path)?,
    })
}

/// Valeur convertie par le facteur de son unité ; unité hors de `units` → erreur.
fn scaled(q: &Quantity, path: &str, units: &[(&str, f64)]) -> Result<f64, ImportError> {
    units
        .iter()
        .find(|(u, _)| u.eq_ignore_ascii_case(&q.unit))
        .map(|(_, factor)| q.value * factor)
        .ok_or_else(|| {
            ImportError::invalid(path, format!("{} {}", q.value, q.unit), "unité inattendue")
        })
}

fn unit<T: TryFrom<f64, Error = UnitError>>(v: f64, path: &str) -> Result<T, ImportError> {
    T::try_from(v).map_err(|e| ImportError::invalid(path, v.to_string(), e))
}
