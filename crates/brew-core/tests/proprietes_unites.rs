//! Propriétés des unités (critère M1, spec §15 ; `docs/design/brew-core-unites.md`).

use brew_core::{Bar, Celsius, Ebc, Liters, Plato, Sg, UnitError};
use proptest::prelude::*;

const TOLERANCE: f64 = 1e-6;

proptest! {
    #[test]
    fn sg_plato_sg(v in Sg::MIN..=Sg::MAX) {
        let sg = Sg::new(v).unwrap();
        let back = sg.to_plato().to_sg().value();
        prop_assert!((back - v).abs() <= TOLERANCE, "{v} → {back}");
    }

    #[test]
    fn plato_sg_plato(v in Plato::MIN..=Plato::MAX) {
        let p = Plato::new(v).unwrap();
        let back = p.to_sg().to_plato().value();
        prop_assert!((back - v).abs() <= TOLERANCE, "{v} → {back}");
    }

    #[test]
    fn celsius_fahrenheit_celsius(v in -50.0..=150.0f64) {
        let back = Celsius::new(v).unwrap().to_fahrenheit().to_celsius().value();
        prop_assert!((back - v).abs() <= TOLERANCE);
    }

    #[test]
    fn bar_psi_bar(v in Bar::MIN..=Bar::MAX) {
        let back = Bar::new(v).unwrap().to_psi().to_bar().value();
        prop_assert!((back - v).abs() <= TOLERANCE);
    }

    #[test]
    fn litres_gallons_litres(v in 0.0..=10_000.0f64) {
        let back = Liters::new(v).unwrap().to_us_gallons().to_liters().value();
        prop_assert!((back - v).abs() <= TOLERANCE);
    }

    #[test]
    fn ebc_srm_ebc(v in 0.0..=1_000.0f64) {
        let back = Ebc::new(v).unwrap().to_srm().to_ebc().value();
        prop_assert!((back - v).abs() <= TOLERANCE);
    }

    /// `new` ne panique jamais ; `Ok` ⇔ valeur finie et dans le domaine.
    #[test]
    fn new_total(v in any::<f64>()) {
        let r = Sg::new(v);
        let attendu = v.is_finite() && (Sg::MIN..=Sg::MAX).contains(&v);
        prop_assert_eq!(r.is_ok(), attendu);
        if !v.is_finite() {
            prop_assert_eq!(r, Err(UnitError::NotFinite));
        }
    }
}

#[cfg(feature = "serde")]
#[test]
fn serde_nombre_nu_valide_a_la_lecture() {
    let sg: Sg = serde_json::from_str("1.067").unwrap();
    assert_eq!(serde_json::to_string(&sg).unwrap(), "1.067");
    assert!(serde_json::from_str::<Sg>("10.67").is_err());
}
