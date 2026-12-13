//! `brew-cli import --dry-run` : aperçu JSON d'une recette, sans rien enregistrer.

use std::io::Write;

use brew_domain::calc::{self, RecipeCalc, targets};
use brew_domain::model::recipe::ImportOrigin;
use brew_import::{ImportProposal, ParsedRecipe};
use serde::Serialize;

use crate::USAGE;

/// Proposition affichée : empreintes des fichiers, sans leur contenu brut.
#[derive(Serialize)]
struct Preview<'a> {
    parser_version: &'a str,
    sha256: &'a str,
    sha256_complement: Option<&'a str>,
    #[serde(flatten)]
    recipe: &'a ParsedRecipe,
    calculated: RecipeCalc,
    gaps: Vec<targets::Gap>,
}

impl<'a> From<&'a ImportProposal> for Preview<'a> {
    fn from(p: &'a ImportProposal) -> Self {
        let ImportOrigin {
            parser_version,
            sha256,
            sha256_complement,
            ..
        } = &p.origin;
        let calculated = calc::recipe(&p.recipe.content, &p.recipe.calc_params());
        Self {
            parser_version,
            sha256,
            sha256_complement: sha256_complement.as_deref(),
            recipe: &p.recipe,
            gaps: targets::gaps(&p.recipe.declared, &calculated),
            calculated,
        }
    }
}

pub fn run(args: &[String]) -> Result<(), String> {
    let (options, files): (Vec<&String>, Vec<&String>) =
        args.iter().partition(|a| a.starts_with("--"));
    if let Some(o) = options.iter().find(|o| *o != &"--dry-run") {
        return Err(format!("option inconnue : {o}\n{USAGE}"));
    }
    if options.is_empty() {
        return Err(format!(
            "seul l'aperçu existe pour l'instant : ajouter --dry-run\n{USAGE}"
        ));
    }
    let (principal, complement) = match files[..] {
        [p] => (p, None),
        [p, c] => (p, Some(c)),
        _ => return Err(USAGE.to_owned()),
    };
    let read = |path: &String| std::fs::read(path).map_err(|e| format!("{path} : {e}"));
    let principal = read(principal)?;
    let complement = complement.map(read).transpose()?;

    let proposals = brew_import::parse(&principal, complement.as_deref())
        .map_err(|e| format!("[{}] {e}", e.code()))?;
    let preview: Vec<Preview<'_>> = proposals.iter().map(Preview::from).collect();
    let json = serde_json::to_string_pretty(&preview).map_err(|e| e.to_string())?;
    writeln!(std::io::stdout(), "{json}").map_err(|e| e.to_string())
}
