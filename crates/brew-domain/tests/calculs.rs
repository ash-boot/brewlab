//! Calculs : jeux faits à la main, cas de panne et propriétés (ADR-0017, note
//! `brew-domain-calc.md`).

use brew_core::{
    Celsius, Days, Ebc, Grams, JoulesPerKgKelvin, Kilograms, Liters, LitersPerHour, LitersPerKg,
    Minutes, Percent, Sg,
};
use brew_domain::calc::{
    self, CalcError, CalcParams, Extract, MashTun, Quantity, apparent_attenuation, brewhouse_yield,
    mash_yield,
};
use brew_domain::model::recipe::{
    CONTENT_SCHEMA, DryHopTiming, FermentableKind, FermentableLine, HopForm, HopLine, HopUse, Mash,
    MashStep, RecipeContent, YeastLine,
};
use proptest::prelude::*;

fn grain(kind: FermentableKind, kg: f64, rendement: f64, ebc: f64) -> FermentableLine {
    FermentableLine {
        name: "fermentable".into(),
        ingredient_ref: None,
        kind,
        amount: Kilograms::new(kg).unwrap(),
        color: Ebc::new(ebc).unwrap(),
        yield_pct: Percent::new(rendement).unwrap(),
    }
}

fn houblon(g: f64, alpha: f64, form: HopForm, use_: HopUse) -> HopLine {
    HopLine {
        name: "houblon".into(),
        ingredient_ref: None,
        amount: Grams::new(g).unwrap(),
        alpha_pct: Percent::new(alpha).unwrap(),
        form,
        use_,
    }
}

fn levure(attenuation: Option<f64>) -> YeastLine {
    YeastLine {
        name: "levure".into(),
        ingredient_ref: None,
        amount: None,
        attenuation_pct: attenuation.map(|a| Percent::new(a).unwrap()),
        pitch_temp: None,
        max_temp: None,
    }
}

fn ebullition(min: f64) -> HopUse {
    HopUse::Boil {
        time: Minutes::new(min).unwrap(),
    }
}

fn hopstand(min: f64, temp: Option<f64>) -> HopUse {
    HopUse::Hopstand {
        time: Minutes::new(min).unwrap(),
        temp: temp.map(|t| Celsius::new(t).unwrap()),
    }
}

/// 5 kg de grain à 80 %, 20 L, 60 min, 15 L d'eau d'empâtage à 66 °C.
fn recette() -> RecipeContent {
    RecipeContent {
        schema: CONTENT_SCHEMA,
        batch_volume: Liters::new(20.0).unwrap(),
        boil_time: Minutes::new(60.0).unwrap(),
        fermentables: vec![grain(FermentableKind::Grain, 5.0, 80.0, 6.0)],
        hops: vec![houblon(50.0, 10.0, HopForm::Leaf, ebullition(60.0))],
        yeasts: vec![levure(Some(75.0))],
        miscs: vec![],
        source_water: None,
        mash: Mash {
            steps: vec![MashStep {
                name: "palier".into(),
                temp: Celsius::new(66.0).unwrap(),
                time: Minutes::new(60.0).unwrap(),
            }],
            infuse_volume: Some(Liters::new(15.0).unwrap()),
            strike_temp: None,
            grain_temp: Some(Celsius::new(20.0).unwrap()),
        },
        fermentation_steps: vec![],
        carbonation: None,
        notes: None,
    }
}

/// 75 %, 1 L de trub, 3 L/h, 2 L de volume mort, 1 L/kg, 4 %, sans cuve.
fn params() -> CalcParams {
    CalcParams {
        efficiency: Some(Percent::new(75.0).unwrap()),
        trub_loss: Liters::new(1.0).unwrap(),
        evaporation: Some(LitersPerHour::new(3.0).unwrap()),
        boil_volume: None,
        dead_space: Some(Liters::new(2.0).unwrap()),
        grain_absorption: Some(LitersPerKg::new(1.0).unwrap()),
        cooling_shrinkage: Percent::new(4.0).unwrap(),
        mash_tun: None,
    }
}

#[track_caller]
fn proche(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} pour {b} ± {tolerance}");
}

fn ibu(r: &RecipeContent) -> f64 {
    calc::recipe(r, &params()).ibu.unwrap().value.value()
}

#[test]
fn recette_calculee_a_la_main() {
    let c = calc::recipe(&recette(), &params());
    // 385,7 × 5 × 0,8 × 0,75 / 20 = 57,855 points.
    proche(c.og.unwrap().value(), 1.057_855, 1e-9);
    // 57,855 × 0,25 = 14,464 points.
    proche(c.fg.unwrap().value(), 1.014_463_75, 1e-9);
    // 43,391 points × 0,13125.
    proche(c.abv.unwrap().value(), 5.695, 1e-3);
    // MCU = 8,3454 × 5 × (6 / 1,97) / 21 = 6,0518 → 5,131 SRM → 10,11 EBC.
    proche(c.color.unwrap().value(), 10.11, 0.02);
    // 21 / 0,96 + 3 = 24,875 L.
    proche(c.pre_boil_volume.unwrap().value(), 24.875, 1e-9);
    // 24,875 + 5 + 2 − 15 = 16,875 L.
    proche(c.sparge_volume.unwrap().value(), 16.875, 1e-9);
    // 66 + 0,41 / 3 × 46 = 72,287 °C.
    proche(c.strike_temp.unwrap().value(), 72.287, 1e-3);
    // Densité avant ébullition : 1 + 0,057855 × 21 / 23,88 = 1,05088.
    // 50 × 10 × 10 / 20 = 250 mg/L × 0,2290 = 57,3 IBU.
    proche(ibu(&recette()), 57.3, 0.1);
}

#[test]
fn sucre_sans_efficacite_et_dilue_dans_le_trub() {
    let mut r = recette();
    r.fermentables
        .push(grain(FermentableKind::Sugar, 0.5, 100.0, 0.0));
    // 57,855 + 385,7 × 0,5 / 21 = 67,038 points.
    let c = calc::recipe(&r, &params());
    proche(c.og.unwrap().value(), 1.067_038, 1e-6);
    // Le sucre n'absorbe pas d'eau et n'est pas à l'empâtage.
    proche(c.sparge_volume.unwrap().value(), 16.875, 1e-9);
    proche(c.strike_temp.unwrap().value(), 72.287, 1e-3);
}

#[test]
fn frappe_corrigee_par_la_cuve() {
    let frappe = |temp: Option<f64>| {
        let p = CalcParams {
            mash_tun: Some(MashTun {
                mass: Kilograms::new(5.0).unwrap(),
                specific_heat: JoulesPerKgKelvin::new(500.0).unwrap(),
                temp: temp.map(|t| Celsius::new(t).unwrap()),
            }),
            ..params()
        };
        calc::recipe(&recette(), &p).strike_temp.unwrap().value()
    };
    // 5 × 500 × 46 / (15 × 4 186) = 1,831 °C de plus.
    proche(frappe(None), 72.287 + 1.831, 1e-3);
    // Cuve préchauffée au palier : correction nulle.
    proche(frappe(Some(66.0)), 72.287, 1e-3);
    assert!(frappe(Some(40.0)) < frappe(Some(20.0)));
}

#[test]
fn ibu_selon_l_usage_et_la_forme() {
    let avec = |form, use_| {
        let mut r = recette();
        r.hops = vec![houblon(50.0, 10.0, form, use_)];
        ibu(&r)
    };
    let reference = avec(HopForm::Leaf, ebullition(60.0));
    proche(
        avec(HopForm::Pellet, ebullition(60.0)),
        reference * 1.1,
        1e-9,
    );
    proche(avec(HopForm::Leaf, HopUse::FirstWort), reference, 1e-9);
    // Hopstand à 100 °C : comme l'ébullition. Sans température : 80 °C.
    proche(
        avec(HopForm::Leaf, hopstand(60.0, Some(100.0))),
        reference,
        1e-9,
    );
    proche(
        avec(HopForm::Leaf, hopstand(20.0, None)),
        avec(HopForm::Leaf, hopstand(20.0, Some(80.0))),
        1e-12,
    );
    let dry_hop = HopUse::DryHop {
        timing: DryHopTiming::DayOfAddition(Days::new(4.0).unwrap()),
    };
    assert_eq!(avec(HopForm::Pellet, dry_hop), 0.0);
}

#[test]
fn rendements_calcules_a_la_main() {
    let mesure = |l: f64, sg: f64| Extract {
        volume: Liters::new(l).unwrap(),
        gravity: Sg::new(sg).unwrap(),
    };
    // 1,050 = 12,39 °P. 24 × 1,050 × 0,1239 = 3,122 kg sur 4 kg = 78,1 %.
    let empatage = mash_yield(&mesure(24.0, 1.050), &recette()).unwrap();
    proche(empatage.value(), 78.1, 0.1);
    // 1,058 = 14,28 °P. 20 × 1,058 × 0,1428 = 3,022 kg sur 4 kg = 75,5 %.
    let trub = Liters::new(1.0).unwrap();
    let brassage = brewhouse_yield(&mesure(20.0, 1.058), &recette(), trub).unwrap();
    proche(brassage.value(), 75.5, 0.2);

    // Même moût avec 0,42 kg de sucre, dont 0,42 × 20 / 21 = 0,4 kg en fermenteur : −10 points.
    let mut r = recette();
    r.fermentables
        .push(grain(FermentableKind::Sugar, 0.42, 100.0, 0.0));
    let sucre = brewhouse_yield(&mesure(20.0, 1.058), &r, trub).unwrap();
    proche(sucre.value(), brassage.value() - 10.0, 1e-9);

    // Rendement supérieur à 100 % : mesure fausse.
    assert_eq!(
        mash_yield(&mesure(60.0, 1.050), &recette()),
        Err(CalcError::OutOfRange(Quantity::Yield))
    );
}

#[test]
fn attenuation_apparente() {
    let sg = |v| Sg::new(v).unwrap();
    proche(
        apparent_attenuation(sg(1.050), sg(1.010)).unwrap().value(),
        80.0,
        1e-9,
    );
    for (og, fg) in [(1.0, 1.0), (1.050, 1.060)] {
        assert!(matches!(
            apparent_attenuation(sg(og), sg(fg)),
            Err(CalcError::OutOfRange(_))
        ));
    }
}

#[test]
fn chaque_calcul_echoue_seul() {
    let p = params();

    let mut r = recette();
    r.yeasts = vec![levure(None)];
    let c = calc::recipe(&r, &p);
    assert!(c.og.is_ok() && c.ibu.is_ok());
    assert_eq!(c.fg, Err(CalcError::Missing(Quantity::Attenuation)));
    assert_eq!(c.abv, c.fg.map(|_| unreachable!()));

    let mut r = recette();
    r.fermentables.clear();
    let c = calc::recipe(&r, &p);
    assert_eq!(c.og.unwrap().value(), 1.0);
    assert_eq!(c.color.unwrap().value(), 0.0);
    for e in [c.sparge_volume.err(), c.strike_temp.err()] {
        assert_eq!(e, Some(CalcError::Missing(Quantity::Grain)));
    }

    let mut r = recette();
    r.batch_volume = Liters::new(0.0).unwrap();
    assert_eq!(
        calc::recipe(&r, &p).og,
        Err(CalcError::OutOfRange(Quantity::BatchVolume))
    );

    let sans_evaporation = CalcParams {
        evaporation: None,
        ..p
    };
    let c = calc::recipe(&recette(), &sans_evaporation);
    assert_eq!(
        c.pre_boil_volume,
        Err(CalcError::Missing(Quantity::Evaporation))
    );
    assert!(c.ibu.is_ok());
}

#[test]
fn plusieurs_levures_la_plus_attenuante() {
    let mut r = recette();
    r.yeasts = vec![levure(Some(70.0)), levure(None), levure(Some(80.0))];
    let fg = calc::recipe(&r, &params()).fg.unwrap().value();
    proche(fg, 1.0 + 0.057_855 * 0.2, 1e-9);
}

#[test]
fn toute_l_eau_a_l_empatage_rincage_nul() {
    let mut r = recette();
    r.mash.infuse_volume = Some(Liters::new(40.0).unwrap());
    assert_eq!(
        calc::recipe(&r, &params()).sparge_volume.unwrap().value(),
        0.0
    );
}

/// Nombre positif de n'importe quel ordre de grandeur, extrêmes compris.
fn positif() -> impl Strategy<Value = f64> {
    prop_oneof![
        Just(0.0),
        Just(f64::MAX),
        Just(f64::MIN_POSITIVE),
        0.0..100.0,
        0.0..1e300
    ]
}

prop_compose! {
    fn recette_quelconque()(
        volume in positif(), duree in positif(),
        grains in prop::collection::vec((positif(), 0.0..=100.0, positif(), 0usize..5), 0..5),
        houblons in prop::collection::vec(
            (positif(), 0.0..=100.0, positif(), prop::option::of(-273.15..=1000.0), 0usize..4), 0..5),
        attenuation in prop::option::of(0.0..=100.0),
        eau in prop::option::of(positif()),
        palier in -273.15..=1000.0,
    ) -> RecipeContent {
        use FermentableKind as K;
        let mut r = recette();
        r.batch_volume = Liters::new(volume).unwrap();
        r.boil_time = Minutes::new(duree).unwrap();
        r.fermentables = grains.into_iter().map(|(kg, rdt, ebc, k)| {
            grain([K::Grain, K::Extract, K::DryExtract, K::Sugar, K::Adjunct][k], kg, rdt, ebc)
        }).collect();
        r.hops = houblons.into_iter().map(|(g, alpha, min, temp, usage)| {
            let usage = match usage {
                0 => ebullition(min),
                1 => HopUse::FirstWort,
                2 => hopstand(min, temp),
                _ => HopUse::DryHop { timing: DryHopTiming::ContactTime(Days::new(min).unwrap()) },
            };
            houblon(g, alpha, HopForm::Pellet, usage)
        }).collect();
        r.yeasts = vec![levure(attenuation)];
        r.mash.infuse_volume = eau.map(|v| Liters::new(v).unwrap());
        r.mash.steps[0].temp = Celsius::new(palier).unwrap();
        r
    }
}

proptest! {
    /// Ni panique ni valeur non finie, quelles que soient la recette et l'installation.
    #[test]
    fn aucune_panique(
        r in recette_quelconque(),
        trub in positif(), evaporation in positif(), absorption in positif(),
        contraction in 0.0..=100.0, cuve in positif(), chaleur in positif(),
    ) {
        let p = CalcParams {
            trub_loss: Liters::new(trub).unwrap(),
            evaporation: Some(LitersPerHour::new(evaporation).unwrap()),
            grain_absorption: Some(LitersPerKg::new(absorption).unwrap()),
            cooling_shrinkage: Percent::new(contraction).unwrap(),
            mash_tun: Some(MashTun {
                mass: Kilograms::new(cuve).unwrap(),
                specific_heat: JoulesPerKgKelvin::new(chaleur).unwrap(),
                temp: None,
            }),
            ..params()
        };
        let c = calc::recipe(&r, &p);
        prop_assert!(c.og.is_err() || c.og.unwrap().value().is_finite());
        prop_assert!(c.ibu.is_err() || c.ibu.unwrap().value.value().is_finite());
        if let (Ok(og), Ok(fg)) = (c.og, c.fg) {
            prop_assert!(fg.value() >= 1.0 && fg.value() <= og.value());
        }
        if let Ok(v) = c.sparge_volume {
            prop_assert!(v.value() >= 0.0);
        }
    }

    /// Sens de variation (ADR-0017, Vérification).
    #[test]
    fn sens_de_variation(
        kg in 2.0..8.0, plus in 0.1..2.0, alpha in 2.0..15.0, min in 5.0..60.0, temp in 60.0..95.0,
    ) {
        let p = params();
        let base = {
            let mut r = recette();
            r.fermentables[0].amount = Kilograms::new(kg).unwrap();
            r.hops = vec![houblon(50.0, alpha, HopForm::Pellet, hopstand(min, Some(temp)))];
            r
        };
        let varie = |f: &dyn Fn(&mut RecipeContent)| {
            let mut r = base.clone();
            f(&mut r);
            calc::recipe(&r, &p)
        };
        let c = calc::recipe(&base, &p);
        let og = |c: &calc::RecipeCalc| c.og.unwrap().value();
        let ibu = |c: &calc::RecipeCalc| c.ibu.unwrap().value.value();
        let couleur = |c: &calc::RecipeCalc| c.color.unwrap().value();

        let lourd = varie(&|r| r.fermentables[0].amount = Kilograms::new(kg + plus).unwrap());
        prop_assert!(og(&lourd) > og(&c));
        prop_assert!(couleur(&lourd) > couleur(&c));
        prop_assert!(og(&varie(&|r| r.batch_volume = Liters::new(20.0 + plus).unwrap())) < og(&c));
        prop_assert!(couleur(&varie(&|r| r.fermentables[0].color = Ebc::new(6.0 + plus).unwrap()))
            > couleur(&c));
        for plus_amer in [
            varie(&|r| r.hops[0].alpha_pct = Percent::new(alpha + plus).unwrap()),
            varie(&|r| r.hops[0].use_ = hopstand(min + plus, Some(temp))),
            varie(&|r| r.hops[0].use_ = hopstand(min, Some(temp + plus))),
        ] {
            prop_assert!(ibu(&plus_amer) > ibu(&c));
        }
        let long = varie(&|r| r.boil_time = Minutes::new(60.0 + plus).unwrap());
        prop_assert!(long.pre_boil_volume.unwrap().value() > c.pre_boil_volume.unwrap().value());
    }
}
