//! Import BeerXML / BeerJSON Brewfather vers `brew-domain` (ADR-0016).
//!
//! Le BeerXML fait foi ; le BeerJSON, facultatif, n'apporte que l'eau source et d'éventuelles
//! étapes de fermentation supplémentaires. Fonctions pures : ni horloge, ni base, ni réseau.
//!
//! Note de conception : `docs/design/brew-import.md`.

mod beerjson;
mod beerxml;
mod decode;
mod error;
mod mapping;
mod pairing;
mod reader;

use brew_core::{Liters, LitersPerHour};
use brew_domain::model::import::ImportWarning;
use brew_domain::model::recipe::{
    DeclaredTargets, ImportFormat, ImportOrigin, RecipeContent, SourceTool,
};
use serde::Serialize;

pub use error::ImportError;

/// Version du parser, enregistrée avec chaque import. Augmente à chaque changement de sortie.
pub const PARSER_VERSION: &str = "1";

/// Recette lue, avec l'origine à enregistrer.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportProposal {
    pub recipe: ParsedRecipe,
    pub origin: ImportOrigin,
}

/// Recette traduite dans les types du domaine.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ParsedRecipe {
    pub name: String,
    pub normalized_name: String,
    pub style: Option<String>,
    pub source_tool: SourceTool,
    pub declared: DeclaredTargets,
    pub source_equipment: Option<SourceEquipment>,
    pub content: RecipeContent,
    pub warnings: Vec<ImportWarning>,
}

/// Équipement décrit par le fichier. Sert aux calculs de l'aperçu, jamais de profil
/// d'équipement (ADR-0017, §3).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct SourceEquipment {
    pub boil_volume: Option<Liters>,
    pub trub_loss: Option<Liters>,
    pub dead_space: Option<Liters>,
    pub evaporation: Option<LitersPerHour>,
}

/// Lit les fichiers reçus : décodage, empreintes, puis traduction.
pub fn parse(
    principal: &[u8],
    complement: Option<&[u8]>,
) -> Result<Vec<ImportProposal>, ImportError> {
    let raw = decode::principal(principal)?;
    let raw_complement = complement.map(decode::complement).transpose()?;
    let sha256 = decode::sha256(principal);
    let sha256_complement = complement.map(decode::sha256);

    Ok(parse_text(&raw, raw_complement.as_deref())?
        .into_iter()
        .map(|recipe| ImportProposal {
            origin: ImportOrigin {
                format: ImportFormat::BeerXml,
                raw: raw.clone(),
                sha256: sha256.clone(),
                raw_complement: raw_complement.clone(),
                sha256_complement: sha256_complement.clone(),
                source_tool: recipe.source_tool,
                parser_version: PARSER_VERSION.to_owned(),
                warnings: recipe.warnings.clone(),
            },
            recipe,
        })
        .collect())
}

/// Lit un texte déjà décodé, tel que conservé dans [`ImportOrigin::raw`].
pub fn parse_text(
    principal: &str,
    complement: Option<&str>,
) -> Result<Vec<ParsedRecipe>, ImportError> {
    let mut recipes = beerxml::parse(principal)?;
    if let Some(text) = complement {
        pairing::apply(&mut recipes, beerjson::parse(text)?)?;
    }
    Ok(recipes)
}
