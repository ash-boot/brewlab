//! Refus d'un import.

use core::fmt;

/// Fichier refusé. Aucune recette n'est produite, même partiellement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportError {
    /// Ni XML ni JSON lisible.
    Malformed {
        detail: String,
    },
    /// BeerJSON fourni comme fichier principal.
    ComplementOnly,
    UnsupportedEncoding {
        encoding: String,
    },
    NoRecipe,
    MissingField {
        path: String,
    },
    InvalidValue {
        path: String,
        value: String,
        reason: String,
    },
    /// Les deux fichiers ne décrivent pas la même recette.
    PairingMismatch {
        detail: String,
    },
}

impl ImportError {
    /// Code stable, repris dans les erreurs de l'API (RFC 9457).
    pub const fn code(&self) -> &'static str {
        match self {
            ImportError::Malformed { .. } => "import.malformed",
            ImportError::ComplementOnly => "import.complement_only",
            ImportError::UnsupportedEncoding { .. } => "import.unsupported_encoding",
            ImportError::NoRecipe => "import.no_recipe",
            ImportError::MissingField { .. } => "import.missing_field",
            ImportError::InvalidValue { .. } => "import.invalid_value",
            ImportError::PairingMismatch { .. } => "import.pairing_mismatch",
        }
    }

    pub(crate) fn invalid(
        path: impl Into<String>,
        value: impl Into<String>,
        reason: impl fmt::Display,
    ) -> Self {
        ImportError::InvalidValue {
            path: path.into(),
            value: value.into(),
            reason: reason.to_string(),
        }
    }
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImportError::Malformed { detail } => write!(f, "fichier illisible : {detail}"),
            ImportError::ComplementOnly => {
                f.write_str("BeerJSON fourni seul : fournir le BeerXML de la recette")
            }
            ImportError::UnsupportedEncoding { encoding } => {
                write!(
                    f,
                    "encodage {encoding} non géré : UTF-8 ou ISO-8859-1 attendu"
                )
            }
            ImportError::NoRecipe => f.write_str("aucune recette dans le fichier"),
            ImportError::MissingField { path } => write!(f, "champ obligatoire absent : {path}"),
            ImportError::InvalidValue {
                path,
                value,
                reason,
            } => write!(f, "valeur invalide « {value} » dans {path} : {reason}"),
            ImportError::PairingMismatch { detail } => {
                write!(
                    f,
                    "les deux fichiers ne décrivent pas la même recette : {detail}"
                )
            }
        }
    }
}

impl std::error::Error for ImportError {}
