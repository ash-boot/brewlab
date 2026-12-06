//! Conversions d'affichage linéaires : °C ↔ °F, bar ↔ psi, L ↔ gal US, EBC ↔ SRM.

use super::{Bar, Celsius, Ebc, Fahrenheit, Liters, Psi, Srm, UsGallons};

/// psi par bar (définition : 1 bar = 100 000 Pa, 1 psi = 6 894,757 293 168 Pa).
pub(super) const PSI_PER_BAR: f64 = 14.503_773_773_022_7;
/// Litres par gallon US (définition exacte).
const LITERS_PER_US_GALLON: f64 = 3.785_411_784;
/// EBC par SRM (convention de Morey, spec §6).
const EBC_PER_SRM: f64 = 1.97;

impl Celsius {
    pub fn to_fahrenheit(self) -> Fahrenheit {
        Fahrenheit::from_conversion(self.0 * 9.0 / 5.0 + 32.0)
    }
}

impl Fahrenheit {
    pub fn to_celsius(self) -> Celsius {
        Celsius::from_conversion((self.0 - 32.0) * 5.0 / 9.0)
    }
}

impl Bar {
    pub fn to_psi(self) -> Psi {
        Psi::from_conversion(self.0 * PSI_PER_BAR)
    }
}

impl Psi {
    pub fn to_bar(self) -> Bar {
        Bar::from_conversion(self.0 / PSI_PER_BAR)
    }
}

impl Liters {
    pub fn to_us_gallons(self) -> UsGallons {
        UsGallons::from_conversion(self.0 / LITERS_PER_US_GALLON)
    }
}

impl UsGallons {
    pub fn to_liters(self) -> Liters {
        Liters::from_conversion(self.0 * LITERS_PER_US_GALLON)
    }
}

impl Ebc {
    pub fn to_srm(self) -> Srm {
        Srm::from_conversion(self.0 / EBC_PER_SRM)
    }
}

impl Srm {
    pub fn to_ebc(self) -> Ebc {
        Ebc::from_conversion(self.0 * EBC_PER_SRM)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_de_reference() {
        let f = |c: f64| Celsius::new(c).unwrap().to_fahrenheit().value();
        assert!((f(0.0) - 32.0).abs() < 1e-12);
        assert!((f(100.0) - 212.0).abs() < 1e-12);
        assert!((Bar::new(1.0).unwrap().to_psi().value() - 14.5038).abs() < 1e-4);
        assert!((UsGallons::new(1.0).unwrap().to_liters().value() - 3.785_411_784).abs() < 1e-12);
    }

    #[test]
    fn bornes_alignees() {
        // Le domaine du type d'affichage est l'image exacte de celui du type canonique.
        assert_eq!(
            Celsius::new(Celsius::MIN).unwrap().to_fahrenheit().value(),
            Fahrenheit::MIN
        );
        assert_eq!(Bar::new(Bar::MAX).unwrap().to_psi().value(), Psi::MAX);
    }
}
