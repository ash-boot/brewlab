//! SG ↔ °P.
//!
//! SG → °P par le polynôme ASBC ; °P → SG en résolvant ce même polynôme par la méthode de
//! Newton, pour que l'aller-retour soit exact (à 1e-6). L'approximation usuelle
//! `SG = 1 + P / (258,6 − P / 258,2 × 227,1)` n'en est pas l'inverse : elle ne sert que de
//! point de départ. Seules les quatre opérations sont utilisées (pas de `libm`).

use super::{Plato, Sg};

pub(super) const SG_MIN: f64 = 0.980;
pub(super) const SG_MAX: f64 = 1.200;
pub(super) const PLATO_MIN: f64 = sg_to_plato(SG_MIN);
pub(super) const PLATO_MAX: f64 = sg_to_plato(SG_MAX);

/// Polynôme ASBC, forme de Horner.
const fn sg_to_plato(sg: f64) -> f64 {
    ((135.997 * sg - 630.272) * sg + 1111.14) * sg - 616.868
}

/// Dérivée du polynôme. Strictement positive pour tout SG (discriminant négatif) : le
/// polynôme est croissant et Newton converge sur le domaine.
const fn d_sg_to_plato(sg: f64) -> f64 {
    (3.0 * 135.997 * sg - 2.0 * 630.272) * sg + 1111.14
}

const NEWTON_MAX_ITER: u32 = 20;
const NEWTON_TOLERANCE: f64 = 1e-12;

fn plato_to_sg(p: f64) -> f64 {
    let mut sg = 1.0 + p / (258.6 - (p / 258.2) * 227.1);
    for _ in 0..NEWTON_MAX_ITER {
        let step = (sg_to_plato(sg) - p) / d_sg_to_plato(sg);
        sg -= step;
        if step.abs() < NEWTON_TOLERANCE {
            break;
        }
    }
    sg
}

impl Sg {
    /// Conversion en degrés Plato (polynôme ASBC).
    pub fn to_plato(self) -> Plato {
        Plato::from_conversion(sg_to_plato(self.0))
    }
}

impl Plato {
    /// Conversion en SG, inverse exact de [`Sg::to_plato`].
    pub fn to_sg(self) -> Sg {
        Sg::from_conversion(plato_to_sg(self.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_de_reference() {
        let p = |sg: f64| Sg::new(sg).unwrap().to_plato().value();
        assert!(p(1.000).abs() < 0.01, "1,000 → {}", p(1.000));
        assert!((p(1.040) - 10.0).abs() < 0.05, "1,040 → {}", p(1.040));
    }

    #[test]
    fn domaine_plato_image_de_sg() {
        assert!((PLATO_MIN - -5.26).abs() < 0.01);
        assert!((PLATO_MAX - 43.91).abs() < 0.01);
    }

    #[test]
    fn derivee_positive_sur_le_domaine() {
        let mut sg = SG_MIN;
        while sg <= SG_MAX {
            assert!(d_sg_to_plato(sg) > 0.0);
            sg += 0.001;
        }
    }
}
