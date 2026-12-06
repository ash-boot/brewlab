//! Unités canoniques (spec §0) et conversions d'affichage.
//!
//! Chaque unité est un newtype `f64` construit par `new`, qui refuse les valeurs non finies et
//! hors du domaine physique. Une valeur d'un type d'unité est donc toujours valide. La
//! plausibilité métier (une OG de 1,300 est improbable) relève de `brew-domain`.

use core::fmt;

mod conversions;
mod gravity;

/// Valeur refusée par le constructeur d'une unité.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnitError {
    /// NaN ou infini.
    NotFinite,
    /// Hors du domaine accepté par l'unité, bornes incluses.
    OutOfRange { min: f64, max: f64 },
}

impl fmt::Display for UnitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnitError::NotFinite => f.write_str("valeur non finie"),
            UnitError::OutOfRange { min, max } => {
                write!(f, "valeur hors du domaine [{min}, {max}]")
            }
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for UnitError {}

/// Valide `v` contre le domaine `[min, max]`.
fn check(v: f64, min: f64, max: f64) -> Result<f64, UnitError> {
    if !v.is_finite() {
        Err(UnitError::NotFinite)
    } else if v < min || v > max {
        Err(UnitError::OutOfRange { min, max })
    } else {
        Ok(v)
    }
}

/// Déclare un newtype d'unité : constructeur validant, accesseur, `TryFrom<f64>` et, avec la
/// feature `serde`, une sérialisation en nombre nu validée à la lecture.
macro_rules! unit {
    ($(#[$doc:meta])* $name:ident, $min:expr, $max:expr) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
        pub struct $name(f64);

        impl $name {
            /// Borne basse du domaine, incluse.
            pub const MIN: f64 = $min;
            /// Borne haute du domaine, incluse.
            pub const MAX: f64 = $max;

            /// Construit la valeur si elle est finie et dans `[MIN, MAX]`.
            pub fn new(v: f64) -> Result<Self, UnitError> {
                check(v, Self::MIN, Self::MAX).map(Self)
            }

            /// Valeur numérique dans l'unité du type.
            pub const fn value(self) -> f64 {
                self.0
            }

            /// Résultat d'une conversion depuis une valeur valide : seul un écart d'arrondi aux
            /// bornes peut sortir du domaine, il y est ramené.
            #[allow(dead_code)] // pas utilisé par les unités sans conversion
            pub(crate) fn from_conversion(v: f64) -> Self {
                Self(v.clamp(Self::MIN, Self::MAX))
            }
        }

        impl TryFrom<f64> for $name {
            type Error = UnitError;
            fn try_from(v: f64) -> Result<Self, UnitError> {
                Self::new(v)
            }
        }

        #[cfg(feature = "serde")]
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_f64(self.0)
            }
        }

        #[cfg(feature = "serde")]
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let v = <f64 as serde::Deserialize>::deserialize(d)?;
                Self::new(v).map_err(serde::de::Error::custom)
            }
        }
    };
}

/// Zéro absolu en °C.
const ABSOLUTE_ZERO_C: f64 = -273.15;

unit!(
    /// Densité relative (SG), unité canonique de la densité.
    Sg,
    gravity::SG_MIN,
    gravity::SG_MAX
);
unit!(
    /// Degrés Plato (affichage). Domaine : image exacte de celui de [`Sg`].
    Plato,
    gravity::PLATO_MIN,
    gravity::PLATO_MAX
);
unit!(
    /// Degrés Celsius, unité canonique des températures.
    Celsius,
    ABSOLUTE_ZERO_C,
    1000.0
);
unit!(
    /// Degrés Fahrenheit (affichage).
    Fahrenheit,
    ABSOLUTE_ZERO_C * 9.0 / 5.0 + 32.0,
    1000.0 * 9.0 / 5.0 + 32.0
);
unit!(
    /// Pression relative en bar, unité canonique des pressions.
    Bar,
    -1.0,
    100.0
);
unit!(
    /// Pression relative en psi (affichage).
    Psi,
    -conversions::PSI_PER_BAR,
    100.0 * conversions::PSI_PER_BAR
);
unit!(
    /// Volume en litres, unité canonique des volumes de moût et d'eau.
    Liters,
    0.0,
    f64::MAX
);
unit!(
    /// Volume en gallons US (affichage).
    UsGallons,
    0.0,
    f64::MAX
);
unit!(
    /// Volume en millilitres (misc liquides).
    Milliliters,
    0.0,
    f64::MAX
);
unit!(
    /// Masse en kilogrammes (fermentables).
    Kilograms,
    0.0,
    f64::MAX
);
unit!(
    /// Masse en grammes (houblons, sels, misc solides).
    Grams,
    0.0,
    f64::MAX
);
unit!(
    /// Durée en minutes.
    Minutes,
    0.0,
    f64::MAX
);
unit!(
    /// Couleur en EBC, unité canonique de la couleur.
    Ebc,
    0.0,
    f64::MAX
);
unit!(
    /// Couleur en SRM (affichage).
    Srm,
    0.0,
    f64::MAX
);
unit!(
    /// Amertume en IBU.
    Ibu,
    0.0,
    f64::MAX
);
unit!(
    /// Concentration en mg/L (ions de l'eau).
    MgPerL,
    0.0,
    f64::MAX
);
unit!(
    /// Carbonatation en volumes de CO₂.
    Co2Volumes,
    0.0,
    f64::MAX
);
unit!(
    /// Pourcentage (alpha, rendement, atténuation, ABV, concentration).
    Percent,
    0.0,
    100.0
);
unit!(
    /// pH.
    Ph,
    0.0,
    14.0
);
unit!(
    /// Durée en jours (fermentation, dry hop).
    Days,
    0.0,
    f64::MAX
);
unit!(
    /// Nombre d'unités (comprimés, sachets), fractionnaire possible.
    Count,
    0.0,
    f64::MAX
);
unit!(
    /// Débit en L/h (évaporation).
    LitersPerHour,
    0.0,
    f64::MAX
);
unit!(
    /// Rapport volume / masse en L/kg (absorption du grain).
    LitersPerKg,
    0.0,
    f64::MAX
);
unit!(
    /// Capacité thermique massique en J/(kg·K).
    JoulesPerKgKelvin,
    0.0,
    f64::MAX
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_refuse_les_valeurs_non_finies() {
        assert_eq!(Sg::new(f64::NAN), Err(UnitError::NotFinite));
        assert_eq!(Liters::new(f64::INFINITY), Err(UnitError::NotFinite));
        assert_eq!(Celsius::new(f64::NEG_INFINITY), Err(UnitError::NotFinite));
    }

    #[test]
    fn new_refuse_hors_domaine_bornes_incluses() {
        assert!(Sg::new(10.67).is_err());
        assert!(Sg::new(Sg::MIN).is_ok());
        assert!(Sg::new(Sg::MAX).is_ok());
        assert!(Grams::new(-0.1).is_err());
        assert!(Celsius::new(-274.0).is_err());
    }
}
