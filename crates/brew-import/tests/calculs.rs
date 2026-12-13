//! Calculs sur les recettes réelles : tolérances de la spec §6.

use brew_domain::calc::targets::{TargetSource, gaps, resolve};
use brew_domain::calc::{self, CalcError, Calibration, Quantity, RecipeCalc};
use brew_import::{ParsedRecipe, parse};

const NEIPA: &[u8] =
    include_bytes!("../../../fixtures/recipes/Brewfather_BeerXML_Neipasuperdelic_20261128.xml");
const BLONDE: &[u8] =
    include_bytes!("../../../fixtures/recipes/Brewfather_BeerXML_SampleBlondeAle_20261128.xml");
const APA: &[u8] =
    include_bytes!("../../../fixtures/recipes/Brewfather_BeerXML_AmericanPaleAle_20261128.xml");
const CITRA: &[u8] = include_bytes!("../../../fixtures/recipes/citra_ipa.xml");

fn recettes() -> Vec<(ParsedRecipe, RecipeCalc)> {
    [NEIPA, BLONDE, APA, CITRA]
        .into_iter()
        .map(|xml| {
            let r = parse(xml, None).unwrap().remove(0).recipe;
            let c = calc::recipe(&r.content, &r.calc_params());
            (r, c)
        })
        .collect()
}

#[track_caller]
fn proche(nom: &str, calcule: f64, declare: f64, tolerance: f64) {
    assert!(
        (calcule - declare).abs() <= tolerance,
        "{nom} : {calcule} pour {declare} ± {tolerance}"
    );
}

#[test]
fn tolerances_de_la_spec() {
    for (r, c) in recettes() {
        let (n, d) = (&r.name, &r.declared);
        proche(n, c.og.unwrap().value(), d.og.unwrap().value(), 0.002);
        proche(n, c.fg.unwrap().value(), d.fg.unwrap().value(), 0.003);
        proche(n, c.abv.unwrap().value(), d.abv.unwrap().value(), 0.1);
        let ebc = d.color.unwrap().value();
        proche(n, c.color.unwrap().value(), ebc, 0.05 * ebc);
        let ibu = d.ibu.unwrap().value();
        let calcule = c.ibu.unwrap();
        proche(n, calcule.value.value(), ibu, 0.15 * ibu);
        assert_eq!(calcule.calibration, Calibration::Uncalibrated);
    }
}

#[test]
fn volume_pre_ebullition_des_exports_brewfather() {
    for (r, c) in recettes().into_iter().take(3) {
        let declare = r.source_equipment.unwrap().boil_volume.unwrap().value();
        // Brewfather écrit le volume au centilitre.
        proche(&r.name, c.pre_boil_volume.unwrap().value(), declare, 0.005);
    }
}

#[test]
fn frappe_citra_sans_cuve() {
    let (r, c) = recettes().remove(3);
    let declare = r.content.mash.strike_temp.unwrap().value();
    proche("frappe", c.strike_temp.unwrap().value(), declare, 0.5);
}

#[test]
fn donnees_absentes_des_fichiers() {
    let toutes = recettes();
    // Aucun export ne donne l'absorption du grain.
    assert_eq!(
        toutes[0].1.sparge_volume,
        Err(CalcError::Missing(Quantity::GrainAbsorption))
    );
    // Citra n'a pas de bloc EQUIPMENT.
    assert_eq!(
        toutes[3].1.pre_boil_volume,
        Err(CalcError::Missing(Quantity::Evaporation))
    );
}

#[test]
fn aucun_ecart_signale_sur_les_fixtures() {
    for (r, c) in recettes() {
        let g = gaps(&r.declared, &c);
        assert_eq!(g.len(), 4);
        assert!(g.iter().all(|g| !g.significant), "{} : {g:?}", r.name);
    }
}

#[test]
fn les_cibles_declarees_pilotent() {
    let (mut r, c) = recettes().remove(0);
    let params = r.calc_params();
    let t = resolve(&r.declared, &c, &params);
    assert_eq!(t.og.unwrap().source, TargetSource::Declared);
    assert_eq!(Some(t.og.unwrap().value), r.declared.og);
    assert_eq!(t.ibu_calibration, None);

    r.declared.ibu = None;
    r.declared.abv = None;
    let t = resolve(&r.declared, &c, &params);
    assert_eq!(t.ibu.unwrap().source, TargetSource::Calculated);
    assert_eq!(t.ibu_calibration, Some(Calibration::Uncalibrated));
    // Alcool recalculé sur les densités déclarées : (1,067 − 1,012) × 131,25.
    proche("abv", t.abv.unwrap().value.value(), 7.219, 0.001);
}
