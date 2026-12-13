//! Appariement BeerXML + BeerJSON (ADR-0016, règles 1 à 3).

use brew_domain::model::import::{ImportWarning, normalize_name};
use brew_domain::model::recipe::SourceTool;

use crate::beerjson::Complement;
use crate::{ImportError, ParsedRecipe};

/// Écart de masse admis sur un fermentable : 1 g, plus le bruit binaire.
const MASS_TOLERANCE_KG: f64 = 0.001 + 1e-9;

/// Complète chaque recette par son BeerJSON. Une recette BeerJSON sans correspondance, ou qui
/// ne décrit pas la même recette, fait refuser l'ensemble.
pub(crate) fn apply(
    recipes: &mut [ParsedRecipe],
    complements: Vec<Complement>,
) -> Result<(), ImportError> {
    let mismatch = |detail: String| Err(ImportError::PairingMismatch { detail });
    let mut paired = vec![false; recipes.len()];
    for c in complements {
        let name = normalize_name(&c.name);
        let mut found = (0..recipes.len()).filter(|&i| recipes[i].normalized_name == name);
        let (first, second) = (found.next(), found.next());
        let i = match (first, second) {
            (Some(i), None) if !paired[i] => i,
            (None, _) => return mismatch(format!("« {} » absente du BeerXML", c.name)),
            _ => return mismatch(format!("plusieurs recettes nommées « {} »", c.name)),
        };
        paired[i] = true;
        let recipe = &mut recipes[i];
        if recipe.source_tool != SourceTool::Brewfather {
            return mismatch("le BeerXML ne vient pas de Brewfather".into());
        }
        same_fermentables(recipe, &c)?;
        recipe.warnings.splice(0..0, differences(recipe, &c));
        recipe.content.source_water = c.source_water;
        if c.fermentation_steps.len() > recipe.content.fermentation_steps.len() {
            recipe.content.fermentation_steps = c.fermentation_steps;
        }
    }
    Ok(())
}

/// Même nombre, mêmes noms, mêmes masses, dans n'importe quel ordre.
fn same_fermentables(r: &ParsedRecipe, c: &Complement) -> Result<(), ImportError> {
    let sorted = |mut v: Vec<(String, f64)>| {
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        v
    };
    let xml = sorted(
        r.content
            .fermentables
            .iter()
            .map(|f| (normalize_name(&f.name), f.amount.value()))
            .collect(),
    );
    let json = sorted(
        c.fermentables
            .iter()
            .map(|(n, kg)| (normalize_name(n), *kg))
            .collect(),
    );
    let detail = if xml.len() != json.len() {
        format!(
            "{} fermentables dans le BeerXML, {} dans le BeerJSON",
            xml.len(),
            json.len()
        )
    } else {
        // Négation voulue : une masse non comparable (NaN) est une différence.
        #[allow(clippy::neg_cmp_op_on_partial_ord)]
        let differs = |a: &(String, f64), b: &(String, f64)| {
            a.0 != b.0 || !((a.1 - b.1).abs() <= MASS_TOLERANCE_KG)
        };
        match xml.iter().zip(&json).find(|(a, b)| differs(a, b)) {
            None => return Ok(()),
            Some((a, b)) => format!("{} {} kg contre {} {} kg", a.0, a.1, b.0, b.1),
        }
    };
    Err(ImportError::PairingMismatch { detail })
}

/// Divergences sur les champs communs. L'usage des houblons n'est pas comparé : le BeerJSON de
/// Brewfather compte les hopstands en ébullition.
fn differences(r: &ParsedRecipe, c: &Complement) -> Vec<ImportWarning> {
    let mut out = Vec::new();
    let mut push = |field: &str, principal: String, complement: String| {
        out.push(ImportWarning::ComplementMismatch {
            field: field.to_owned(),
            principal,
            complement,
        });
    };
    // Le BeerXML arrondit les densités à 3 décimales, le BeerJSON à 4.
    for (field, a, b, tolerance) in [
        ("og", r.declared.og.map(|v| v.value()), c.og, 0.000_51),
        ("fg", r.declared.fg.map(|v| v.value()), c.fg, 0.000_51),
        ("abv", r.declared.abv.map(|v| v.value()), c.abv, 0.011),
    ] {
        if let (Some(a), Some(b)) = (a, b)
            && (a - b).abs() > tolerance
        {
            push(field, a.to_string(), b.to_string());
        }
    }

    let hop = |name: &str, g: f64, alpha: f64| format!("{name} {g:.1} g {alpha:.1} %");
    let mut xml: Vec<String> = r
        .content
        .hops
        .iter()
        .map(|h| hop(&h.name, h.amount.value(), h.alpha_pct.value()))
        .collect();
    let mut json: Vec<String> = c.hops.iter().map(|(n, g, a)| hop(n, *g, *a)).collect();
    xml.sort();
    json.sort();
    if xml != json {
        push("hops", xml.join(", "), json.join(", "));
    }

    let xml: Vec<&str> = r.content.yeasts.iter().map(|y| y.name.as_str()).collect();
    let json: Vec<&str> = c.yeasts.iter().map(String::as_str).collect();
    if xml != json {
        push("yeasts", xml.join(", "), json.join(", "));
    }
    out
}
