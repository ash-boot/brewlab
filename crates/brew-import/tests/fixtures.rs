//! Critères M2 (spec §15) sur les recettes réelles, et cas de panne de la note de conception.

use brew_domain::model::import::ImportWarning;
use brew_domain::model::recipe::{
    Amount, DryHopTiming, HopUse, MiscKind, MiscUse, RecipeContent, SourceTool,
};
use brew_import::{ImportError, ParsedRecipe, parse, parse_text};
use proptest::prelude::*;

const NEIPA: &[u8] =
    include_bytes!("../../../fixtures/recipes/Brewfather_BeerXML_Neipasuperdelic_20261128.xml");
const NEIPA_JSON: &[u8] =
    include_bytes!("../../../fixtures/recipes/Brewfather_BeerJSON_Neipasuperdelic_20261128.json");
const BLONDE: &[u8] =
    include_bytes!("../../../fixtures/recipes/Brewfather_BeerXML_SampleBlondeAle_20261128.xml");
const BLONDE_JSON: &[u8] =
    include_bytes!("../../../fixtures/recipes/Brewfather_BeerJSON_SampleBlondeAle_20261128.json");
const APA: &[u8] =
    include_bytes!("../../../fixtures/recipes/Brewfather_BeerXML_AmericanPaleAle_20261128.xml");
const CITRA: &[u8] = include_bytes!("../../../fixtures/recipes/citra_ipa.xml");

fn one(xml: &[u8], json: Option<&[u8]>) -> ParsedRecipe {
    let mut v = parse(xml, json).unwrap();
    assert_eq!(v.len(), 1);
    v.remove(0).recipe
}

fn code(xml: &[u8], json: Option<&[u8]>) -> &'static str {
    parse(xml, json).unwrap_err().code()
}

/// Remplace `from` dans la NEIPA ; échoue si le texte n'y est pas.
fn neipa_with(from: &str, to: &str) -> Vec<u8> {
    let s = std::str::from_utf8(NEIPA).unwrap();
    assert!(s.contains(from), "{from}");
    s.replacen(from, to, 1).into_bytes()
}

#[test]
fn neipa_appariee() {
    let r = one(NEIPA, Some(NEIPA_JSON));
    let hopstands: Vec<_> = r
        .content
        .hops
        .iter()
        .filter(|h| matches!(h.use_, HopUse::Hopstand { .. }))
        .collect();
    assert_eq!(hopstands.len(), 1);
    assert_eq!(hopstands[0].name, "Superdelic");
    assert_eq!(hopstands[0].amount.value(), 80.0);

    let days: Vec<f64> = r
        .content
        .hops
        .iter()
        .filter_map(|h| match h.use_ {
            HopUse::DryHop {
                timing: DryHopTiming::DayOfAddition(d),
            } => Some(d.value()),
            _ => None,
        })
        .collect();
    assert_eq!(days, [1.0, 10.0]);

    let rincage = r
        .content
        .miscs
        .iter()
        .filter(|m| m.use_ == MiscUse::Sparge)
        .inspect(|m| assert!(matches!(m.kind, MiscKind::WaterAgent { .. })))
        .count();
    assert_eq!(rincage, 4);

    let eau = r.content.source_water.unwrap();
    assert!(eau.name.contains("Perreux"));
    assert_eq!(eau.ions.ca.value(), 104.0);
    // Aucune divergence entre les deux exports d'une même recette.
    assert!(
        !r.warnings
            .iter()
            .any(|w| matches!(w, ImportWarning::ComplementMismatch { .. })),
        "{:?}",
        r.warnings
    );
}

#[test]
fn sans_complement_pas_d_eau_source() {
    assert_eq!(one(NEIPA, None).content.source_water, None);
}

#[test]
fn blonde_hopstands_et_whirlfloc() {
    let r = one(BLONDE, Some(BLONDE_JSON));
    let hopstands: Vec<_> = r
        .content
        .hops
        .iter()
        .filter_map(|h| match h.use_ {
            HopUse::Hopstand { time, temp } => {
                Some((h.name.as_str(), time.value(), temp.unwrap().value()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(hopstands, [("Saaz", 20.0, 80.0), ("Amarillo", 20.0, 80.0)]);
    let whirlfloc = r
        .content
        .miscs
        .iter()
        .find(|m| m.name == "Whirlfloc")
        .unwrap();
    assert!(matches!(whirlfloc.amount, Amount::Count(c) if c.value() == 0.5));
}

#[test]
fn citra_generique_en_latin1() {
    let r = one(CITRA, None);
    assert_eq!(r.source_tool, SourceTool::Generic);
    assert!(r.content.notes.as_deref().unwrap().contains("équilibrée"));
    let couleurs: Vec<f64> = r
        .content
        .fermentables
        .iter()
        .map(|f| f.color.value())
        .collect();
    assert_eq!(couleurs, [6.0, 3.0]);
    assert_eq!(r.declared.color.unwrap().value(), 11.0);
    assert!(r.warnings.contains(&ImportWarning::AssumedUnit {
        path: "EST_COLOR".into(),
        unit: "EBC".into()
    }));
    assert!(r.content.hops.iter().any(|h| matches!(
        h.use_,
        HopUse::DryHop { timing: DryHopTiming::ContactTime(d) } if d.value() == 4.0
    )));
    assert_eq!(r.content.mash.strike_temp.unwrap().value(), 73.2);
    // La garde en bouteille n'est pas une étape de fermentation.
    assert_eq!(r.content.fermentation_steps.len(), 1);
    assert!(
        r.warnings
            .iter()
            .any(|w| matches!(w, ImportWarning::IgnoredField { path, .. } if path == "AGE"))
    );
}

#[test]
fn apa_brewfather_malgre_le_nom_du_brasseur() {
    let r = one(APA, None);
    assert_eq!(r.source_tool, SourceTool::Brewfather);
    let etapes: Vec<_> = r
        .content
        .fermentation_steps
        .iter()
        .map(|s| (s.name.as_str(), s.temp.value(), s.duration.value()))
        .collect();
    assert_eq!(
        etapes,
        [
            ("Primaire", 18.0, 2.0),
            ("Secondaire", 24.0, 10.0),
            ("Tertiaire", 2.0, 3.0)
        ]
    );
}

#[test]
fn evaporation_convertie_en_litres_par_heure() {
    for (xml, attendu) in [(APA, 4.5), (NEIPA, 3.0), (BLONDE, 3.0)] {
        let e = one(xml, None).source_equipment.unwrap();
        let v = e.evaporation.unwrap().value();
        assert!((v - attendu).abs() < 1e-6, "{v}");
    }
}

#[test]
fn appariement_refuse() {
    assert_eq!(code(NEIPA, Some(BLONDE_JSON)), "import.pairing_mismatch");
    assert_eq!(code(BLONDE, Some(NEIPA_JSON)), "import.pairing_mismatch");
    assert_eq!(code(CITRA, Some(NEIPA_JSON)), "import.pairing_mismatch");
    // Même nom, masse changée de 10 g.
    let xml = neipa_with("<AMOUNT>4.5</AMOUNT>", "<AMOUNT>4.51</AMOUNT>");
    assert_eq!(code(&xml, Some(NEIPA_JSON)), "import.pairing_mismatch");
    // 1 g : admis.
    let xml = neipa_with("<AMOUNT>4.5</AMOUNT>", "<AMOUNT>4.501</AMOUNT>");
    assert!(parse(&xml, Some(NEIPA_JSON)).is_ok());
}

#[test]
fn divergence_signalee_sans_bloquer() {
    let xml = neipa_with("<ALPHA>10.5</ALPHA>", "<ALPHA>12.5</ALPHA>");
    let r = one(&xml, Some(NEIPA_JSON));
    assert!(matches!(
        &r.warnings[0],
        ImportWarning::ComplementMismatch { field, .. } if field == "hops"
    ));
    assert_eq!(r.content.hops[0].alpha_pct.value(), 12.5);
}

#[test]
fn erreurs_avec_leur_chemin() {
    let xml = neipa_with("<ALPHA>10.5</ALPHA>", "");
    assert_eq!(
        parse(&xml, None).unwrap_err(),
        ImportError::MissingField {
            path: "RECIPE[0]/HOPS/HOP[0]/ALPHA".into()
        }
    );
    for (from, to) in [
        ("<ALPHA>10.5</ALPHA>", "<ALPHA>-3</ALPHA>"),
        ("<ALPHA>10.5</ALPHA>", "<ALPHA>NaN</ALPHA>"),
        ("<ALPHA>10.5</ALPHA>", "<ALPHA>10,5</ALPHA>"),
        ("<USE>Aroma</USE>", "<USE>Bidon</USE>"),
        ("<OG>1.067</OG>", "<OG>16.4 P</OG>"),
        ("2 pkg", "2 louches"),
    ] {
        let xml = neipa_with(from, to);
        assert_eq!(code(&xml, None), "import.invalid_value", "{to}");
    }
}

#[test]
fn fichiers_refuses() {
    let dtd = br#"<!DOCTYPE r [<!ENTITY a "aaaa">]><RECIPES><RECIPE>&a;</RECIPE></RECIPES>"#;
    for (xml, attendu) in [
        (&b""[..], "import.malformed"),
        (b"bonjour", "import.malformed"),
        (b"{}", "import.malformed"),
        (NEIPA_JSON, "import.complement_only"),
        (&NEIPA[..NEIPA.len() / 2], "import.malformed"),
        (dtd, "import.malformed"),
        (b"<RECIPES/>", "import.no_recipe"),
        (b"<RECIPES><RECIPE/></RECIPES>", "import.missing_field"),
    ] {
        assert_eq!(code(xml, None), attendu);
    }
    assert_eq!(code(NEIPA, Some(b"{}")), "import.malformed");
    assert_eq!(code(NEIPA, Some(NEIPA)), "import.malformed");
}

#[test]
fn options_non_representees_signalees() {
    let xml = neipa_with(
        "<ADD_AFTER_BOIL>false</ADD_AFTER_BOIL>",
        "<ADD_AFTER_BOIL>true</ADD_AFTER_BOIL>",
    );
    assert!(one(&xml, None).warnings.iter().any(|w| matches!(
        w,
        ImportWarning::UnsupportedFlag { path } if path.ends_with("FERMENTABLE[0]/ADD_AFTER_BOIL")
    )));
}

#[test]
fn deux_recettes_dans_un_fichier() {
    let s = std::str::from_utf8(NEIPA).unwrap();
    let (debut, fin) = (
        s.find("<RECIPE>").unwrap(),
        s.rfind("</RECIPE>").unwrap() + "</RECIPE>".len(),
    );
    let recette = &s[debut..fin];
    let autre = recette.replacen("Neipa", "Autre", 1);
    let deux = format!("<RECIPES>{autre}{recette}</RECIPES>");
    let v = parse(deux.as_bytes(), Some(NEIPA_JSON)).unwrap();
    assert!(v[0].recipe.content.source_water.is_none());
    assert!(v[1].recipe.content.source_water.is_some());

    // Deux recettes de même nom : impossible de choisir.
    let doublon = format!("<RECIPES>{recette}{recette}</RECIPES>");
    assert_eq!(
        code(doublon.as_bytes(), Some(NEIPA_JSON)),
        "import.pairing_mismatch"
    );
}

#[test]
fn imbrication_profonde_sans_debordement() {
    let n = 100_000;
    let xml = format!("{}{}", "<a>".repeat(n), "</a>".repeat(n));
    assert!(parse(xml.as_bytes(), None).is_err());
}

#[test]
fn texte_brut_relu_a_l_identique() {
    for (xml, json) in [
        (NEIPA, Some(NEIPA_JSON)),
        (BLONDE, Some(BLONDE_JSON)),
        (APA, None),
        (CITRA, None),
    ] {
        let p = parse(xml, json).unwrap().remove(0);
        let relu = parse_text(&p.origin.raw, p.origin.raw_complement.as_deref()).unwrap();
        assert_eq!(relu, [p.recipe]);
    }
}

#[test]
fn contenu_json_aller_retour() {
    for xml in [NEIPA, BLONDE, APA, CITRA] {
        let c = one(xml, None).content;
        let json = serde_json::to_string(&c).unwrap();
        assert_eq!(serde_json::from_str::<RecipeContent>(&json).unwrap(), c);
    }
}

proptest! {
    #[test]
    fn octets_quelconques_sans_panique(b in prop::collection::vec(any::<u8>(), 0..400)) {
        let _ = parse(&b, Some(&b));
    }

    /// Recette réelle abîmée : jamais de panique, quel que soit l'octet remplacé.
    #[test]
    fn recette_abimee_sans_panique(
        coups in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..8),
        citra in any::<bool>(),
    ) {
        let mut b = if citra { CITRA } else { NEIPA }.to_vec();
        for (i, v) in coups {
            let i = i.index(b.len());
            b[i] = v;
        }
        let _ = parse(&b, Some(NEIPA_JSON));
    }

    /// L'ordre des fermentables ne compte pas dans l'appariement.
    #[test]
    fn appariement_sans_ordre(ordre in Just(vec![0usize, 1, 2]).prop_shuffle()) {
        let mut json: serde_json::Value = serde_json::from_slice(NEIPA_JSON).unwrap();
        let liste = json["beerjson"]["recipes"][0]["ingredients"]["fermentable_additions"]
            .as_array_mut()
            .unwrap();
        *liste = ordre.iter().map(|&i| liste[i].clone()).collect();
        let json = serde_json::to_vec(&json).unwrap();
        prop_assert!(parse(NEIPA, Some(&json)).is_ok());
    }
}
