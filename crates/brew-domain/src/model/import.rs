//! Ce que l'import laisse au modèle : avertissements et nom normalisé (spec §5.1, ADR-0016).

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Point à signaler à l'utilisateur. Aucun n'empêche l'import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum ImportWarning {
    /// Agent d'eau non reconnu : conservé sous son nom.
    UnknownWaterAgent { name: String },
    /// Température de hopstand absente : à saisir au démarrage du lot.
    HopstandTempMissing { hop: String },
    /// Les deux fichiers divergent ; la valeur du principal est gardée.
    ComplementMismatch {
        field: String,
        principal: String,
        complement: String,
    },
    /// Option de la source que Brewlab ne sait pas représenter.
    UnsupportedFlag { path: String },
    /// Valeur sans unité : unité supposée.
    AssumedUnit { path: String, unit: String },
    /// Champ renseigné mais non repris. Un avertissement par champ, toutes lignes confondues.
    IgnoredField {
        path: String,
        count: u32,
        sample: String,
    },
}

/// Nom normalisé : minuscules, sans accents, ponctuation réduite à une espace.
pub fn normalize_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut gap = false;
    for c in name
        .nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
    {
        if !c.is_alphanumeric() {
            gap = true;
            continue;
        }
        if gap && !out.is_empty() {
            out.push(' ');
        }
        gap = false;
        match c {
            'œ' => out.push_str("oe"),
            'æ' => out.push_str("ae"),
            'ß' => out.push_str("ss"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nom_normalise() {
        for (nom, attendu) in [
            ("Neipa superdelic", "neipa superdelic"),
            ("  Bière d'Été — n°2 ! ", "biere d ete n 2"),
            ("Oats, Flaked", "oats flaked"),
            ("Cœur de HOUBLON", "coeur de houblon"),
            ("Brew Monk™", "brew monktm"),
            ("…", ""),
        ] {
            assert_eq!(normalize_name(nom), attendu);
        }
    }

    #[test]
    fn nom_normalise_est_stable() {
        let n = normalize_name("Pâle Ale/Été");
        assert_eq!(normalize_name(&n), n);
    }

    #[test]
    fn avertissement_json() {
        let w = ImportWarning::UnknownWaterAgent {
            name: "Antioxin SBT".into(),
        };
        let json = serde_json::to_string(&w).unwrap();
        assert_eq!(
            json,
            r#"{"kind":"unknown_water_agent","name":"Antioxin SBT"}"#
        );
        assert_eq!(serde_json::from_str::<ImportWarning>(&json).unwrap(), w);
    }
}
