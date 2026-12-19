//! BeerXML 1.0, Brewfather ou générique (spec §5.1, table des correspondances).

use std::collections::HashSet;

use brew_core::{Days, Ebc, Liters, LitersPerHour, Percent, Srm};
use brew_domain::model::import::{ImportWarning, normalize_name};
use brew_domain::model::recipe::{
    CONTENT_SCHEMA, DeclaredTargets, DryHopTiming, FermentableLine, FermentationStep, HopLine,
    HopUse, Mash, MashStep, MiscKind, MiscLine, MiscUse, RecipeContent, SaltOrAcid, SourceTool,
    YeastLine,
};

use crate::mapping::{self, clean, key};
use crate::reader::{Elem, Used, split_measure};
use crate::{ImportError, ParsedRecipe, SourceEquipment};

const MINUTES_PER_DAY: f64 = 1440.0;
const CELSIUS: &[&str] = &["C", "°C"];
const LITERS: &[&str] = &["L"];
const PERCENT: &[&str] = &["%"];
const MINUTES: &[&str] = &["min"];

pub(crate) fn parse(text: &str) -> Result<Vec<ParsedRecipe>, ImportError> {
    if text.trim_start().starts_with('{') {
        return Err(
            match serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(text) {
                Ok(m) if m.contains_key("beerjson") => ImportError::ComplementOnly,
                _ => ImportError::Malformed {
                    detail: "BeerXML attendu".into(),
                },
            },
        );
    }
    // Les DTD sont refusées par défaut : pas d'expansion d'entités.
    let doc = roxmltree::Document::parse(text).map_err(|e| ImportError::Malformed {
        detail: e.to_string(),
    })?;
    let used = Used::new(HashSet::new());
    let recipes = doc
        .descendants()
        .filter(|n| n.has_tag_name("RECIPE"))
        .enumerate()
        .map(|(i, n)| recipe(&Elem::new(n, format!("RECIPE[{i}]"), &used)))
        .collect::<Result<Vec<_>, _>>()?;
    if recipes.is_empty() {
        return Err(ImportError::NoRecipe);
    }
    Ok(recipes)
}

fn recipe(r: &Elem<'_, '_>) -> Result<ParsedRecipe, ImportError> {
    let mut warnings = Vec::new();
    let brewfather = r.text("BREWER").as_deref() == Some("Brewfather") || r.has_tag_prefix("BF_");
    let source_tool = if brewfather {
        SourceTool::Brewfather
    } else {
        SourceTool::Generic
    };

    let name = r.required("NAME")?;
    let content = RecipeContent {
        schema: CONTENT_SCHEMA,
        batch_volume: r.required_unit("BATCH_SIZE", LITERS)?,
        boil_time: r.required_unit("BOIL_TIME", MINUTES)?,
        fermentables: each(r, "FERMENTABLES", "FERMENTABLE", |e| {
            fermentable(e, &mut warnings)
        })?,
        hops: each(r, "HOPS", "HOP", |e| hop(e, source_tool, &mut warnings))?,
        yeasts: each(r, "YEASTS", "YEAST", yeast)?,
        miscs: each(r, "MISCS", "MISC", |e| misc(e, &mut warnings))?,
        source_water: None,
        mash: mash(r)?,
        fermentation_steps: fermentation(r)?,
        carbonation: r.unit("CARBONATION", &["vol", "vols"])?,
        notes: r.text("NOTES"),
    };
    let declared = declared(r, &mut warnings)?;
    let source_equipment = equipment(r)?;
    let style = r.child("STYLE").and_then(|s| s.text("NAME"));
    warnings.extend(r.ignored());

    Ok(ParsedRecipe {
        normalized_name: normalize_name(&name),
        name,
        style,
        source_tool,
        declared,
        source_equipment,
        content,
        warnings,
    })
}

fn each<'a, 'i, T>(
    r: &Elem<'a, 'i>,
    container: &str,
    item: &str,
    f: impl FnMut(&Elem<'a, 'i>) -> Result<T, ImportError>,
) -> Result<Vec<T>, ImportError> {
    r.list(container, item).iter().map(f).collect()
}

fn declared(
    r: &Elem<'_, '_>,
    warnings: &mut Vec<ImportWarning>,
) -> Result<DeclaredTargets, ImportError> {
    // `EST_*` répète la valeur chez Brewfather, et la porte seul ailleurs.
    let first = |a: &str, b: &str, units: &[&str]| -> Result<Option<(String, f64)>, ImportError> {
        let (va, vb) = (r.number(a, units)?, r.number(b, units)?);
        Ok(va
            .map(|v| (a.to_owned(), v))
            .or(vb.map(|v| (b.to_owned(), v))))
    };
    let sg = |a, b| {
        first(a, b, &["SG"])?
            .map(|(field, v)| r.convert(&field, v))
            .transpose()
    };
    Ok(DeclaredTargets {
        og: sg("OG", "EST_OG")?,
        fg: sg("FG", "EST_FG")?,
        abv: first("ABV", "EST_ABV", PERCENT)?
            .map(|(field, v)| r.convert(&field, v))
            .transpose()?,
        ibu: r.unit("IBU", &["IBU", "IBUs"])?,
        color: declared_color(r, warnings)?,
        efficiency: r.unit("EFFICIENCY", PERCENT)?,
    })
}

/// Couleur déclarée. Sans unité : celle des `DISPLAY_COLOR` des fermentables, sinon SRM.
fn declared_color(
    r: &Elem<'_, '_>,
    warnings: &mut Vec<ImportWarning>,
) -> Result<Option<Ebc>, ImportError> {
    const FIELD: &str = "EST_COLOR";
    let Some((v, mut unit)) = r.measure(FIELD)? else {
        return Ok(None);
    };
    if unit.is_empty() {
        unit = r
            .list("FERMENTABLES", "FERMENTABLE")
            .iter()
            .filter_map(|f| f.peek("DISPLAY_COLOR"))
            .find_map(|t| split_measure(&t).map(|(_, u)| u.to_owned()))
            .filter(|u| !u.is_empty())
            .unwrap_or_else(|| "SRM".to_owned());
        warnings.push(ImportWarning::AssumedUnit {
            path: FIELD.to_owned(),
            unit: unit.clone(),
        });
    }
    color(r, FIELD, v, &unit).map(Some)
}

/// Couleur en EBC. Le °L est assimilé au SRM (ADR-0017, §5).
fn color(e: &Elem<'_, '_>, field: &str, v: f64, unit: &str) -> Result<Ebc, ImportError> {
    match unit.to_ascii_uppercase().as_str() {
        "EBC" => e.convert(field, v),
        "SRM" | "L" | "°L" => {
            let ebc = e.convert::<Srm>(field, v)?.to_ebc();
            e.convert(field, clean(ebc.value()))
        }
        _ => Err(e.invalid(
            field,
            &format!("{v} {unit}"),
            format_args!("unité de couleur « {unit} » inconnue"),
        )),
    }
}

fn fermentable(
    e: &Elem<'_, '_>,
    warnings: &mut Vec<ImportWarning>,
) -> Result<FermentableLine, ImportError> {
    for flag in ["ADD_AFTER_BOIL", "NOT_FERMENTABLE"] {
        if e.flag(flag)? == Some(true) {
            warnings.push(ImportWarning::UnsupportedFlag { path: e.path(flag) });
        }
    }
    let kind = e.required("TYPE")?;
    let lovibond = e.number("COLOR", &["L", "°L", "SRM"])?;
    let color = match (e.measure("DISPLAY_COLOR")?, lovibond) {
        (Some((v, unit)), _) if !unit.is_empty() => color(e, "DISPLAY_COLOR", v, &unit)?,
        (_, Some(v)) => color(e, "COLOR", v, "L")?,
        _ => return Err(e.missing("COLOR")),
    };
    Ok(FermentableLine {
        name: e.required("NAME")?,
        ingredient_ref: None,
        kind: mapping::fermentable_kind(&kind)
            .ok_or_else(|| e.invalid("TYPE", &kind, "type de fermentable inconnu"))?,
        amount: e.required_unit("AMOUNT", &["kg"])?,
        color,
        yield_pct: e.required_unit("YIELD", PERCENT)?,
    })
}

fn hop(
    e: &Elem<'_, '_>,
    tool: SourceTool,
    warnings: &mut Vec<ImportWarning>,
) -> Result<HopLine, ImportError> {
    let name = e.required("NAME")?;
    let usage = e.required("USE")?;
    let use_ = match key(&usage).as_str() {
        "boil" => HopUse::Boil {
            time: e.required_unit("TIME", MINUTES)?,
        },
        "firstwort" => HopUse::FirstWort,
        "aroma" | "whirlpool" => {
            let (t, h) = (
                e.unit("TEMPERATURE", CELSIUS)?,
                e.unit("HOP_TEMP", CELSIUS)?,
            );
            let temp = t.or(h);
            if temp.is_none() {
                warnings.push(ImportWarning::HopstandTempMissing { hop: name.clone() });
            }
            HopUse::Hopstand {
                time: e.required_unit("TIME", MINUTES)?,
                temp,
            }
        }
        "dryhop" => {
            let minutes = e
                .number("TIME", MINUTES)?
                .ok_or_else(|| e.missing("TIME"))?;
            let days: Days = e.convert("TIME", clean(minutes / MINUTES_PER_DAY))?;
            // Brewfather écrit le jour d'ajout (I3), le standard la durée de contact.
            let timing = match tool {
                SourceTool::Brewfather => DryHopTiming::DayOfAddition(days),
                SourceTool::Generic => DryHopTiming::ContactTime(days),
            };
            HopUse::DryHop { timing }
        }
        _ => return Err(e.invalid("USE", &usage, "usage de houblon inconnu")),
    };
    let form = e.required("FORM")?;
    let kg = e
        .number("AMOUNT", &["kg"])?
        .ok_or_else(|| e.missing("AMOUNT"))?;
    Ok(HopLine {
        name,
        ingredient_ref: None,
        amount: e.convert("AMOUNT", clean(kg * 1000.0))?,
        alpha_pct: e.required_unit("ALPHA", PERCENT)?,
        form: mapping::hop_form(&form)
            .ok_or_else(|| e.invalid("FORM", &form, "forme de houblon inconnue"))?,
        use_,
    })
}

fn yeast(e: &Elem<'_, '_>) -> Result<YeastLine, ImportError> {
    Ok(YeastLine {
        name: e.required("NAME")?,
        ingredient_ref: None,
        amount: mapping::amount(e)?,
        attenuation_pct: e.unit("ATTENUATION", PERCENT)?,
        pitch_temp: e.unit("MIN_TEMPERATURE", CELSIUS)?,
        max_temp: e.unit("MAX_TEMPERATURE", CELSIUS)?,
    })
}

fn misc(e: &Elem<'_, '_>, warnings: &mut Vec<ImportWarning>) -> Result<MiscLine, ImportError> {
    let name = e.required("NAME")?;
    let usage = e.required("USE")?;
    let kind_text = e.peek("TYPE").ok_or_else(|| e.missing("TYPE"))?;

    let (kind, use_) = if key(&kind_text) == "wateragent" {
        e.text("TYPE");
        let agent = mapping::water_agent(&name);
        if let SaltOrAcid::Unknown { name } = &agent {
            warnings.push(ImportWarning::UnknownWaterAgent { name: name.clone() });
        }
        let use_ = if key(&usage) == "sparge" {
            MiscUse::Sparge
        } else {
            MiscUse::Mash
        };
        (MiscKind::WaterAgent { agent }, use_)
    } else {
        // Type sans équivalent : rangé dans `Other`, et signalé comme champ ignoré.
        let kind = mapping::misc_kind(&kind_text);
        if kind.is_some() {
            e.text("TYPE");
        }
        let use_ = match key(&usage).as_str() {
            "mash" => MiscUse::Mash,
            "sparge" => MiscUse::Sparge,
            "firstwort" => MiscUse::FirstWort,
            "boil" => MiscUse::Boil {
                time: e.required_unit("TIME", MINUTES)?,
            },
            "flameout" => MiscUse::Flameout,
            "whirlpool" | "hopstand" => MiscUse::Hopstand,
            "primary" => MiscUse::Primary,
            "secondary" => MiscUse::Secondary,
            "bottling" => MiscUse::Bottling,
            _ => return Err(e.invalid("USE", &usage, "usage inconnu")),
        };
        (kind.unwrap_or(MiscKind::Other), use_)
    };
    // Une durée nulle n'apporte rien : inutile de la signaler comme ignorée.
    if e.peek("TIME").and_then(|t| t.parse::<f64>().ok()) == Some(0.0) {
        e.text("TIME");
    }
    Ok(MiscLine {
        name,
        ingredient_ref: None,
        kind,
        amount: mapping::amount(e)?.ok_or_else(|| e.missing("AMOUNT"))?,
        use_,
    })
}

fn mash(r: &Elem<'_, '_>) -> Result<Mash, ImportError> {
    let Some(m) = r.child("MASH") else {
        return Ok(Mash {
            steps: vec![],
            infuse_volume: None,
            strike_temp: None,
            grain_temp: None,
        });
    };
    let steps = m.list("MASH_STEPS", "MASH_STEP");
    let first = steps.first();
    Ok(Mash {
        infuse_volume: first.map_or(Ok(None), |s| s.unit("INFUSE_AMOUNT", LITERS))?,
        strike_temp: first.map_or(Ok(None), |s| s.unit("INFUSE_TEMP", CELSIUS))?,
        grain_temp: m.unit("GRAIN_TEMP", CELSIUS)?,
        steps: steps
            .iter()
            .enumerate()
            .map(|(i, s)| {
                Ok(MashStep {
                    name: s
                        .text("NAME")
                        .unwrap_or_else(|| format!("Palier {}", i + 1)),
                    temp: s.required_unit("STEP_TEMP", CELSIUS)?,
                    time: s.required_unit("STEP_TIME", MINUTES)?,
                })
            })
            .collect::<Result<_, ImportError>>()?,
    })
}

/// Étapes `PRIMARY_*`, `SECONDARY_*`, `TERTIARY_*`. Sans température, l'étape n'est pas
/// reprise et sa durée est signalée comme ignorée.
fn fermentation(r: &Elem<'_, '_>) -> Result<Vec<FermentationStep>, ImportError> {
    r.text("FERMENTATION_STAGES");
    let mut steps = Vec::new();
    for (prefix, name) in [
        ("PRIMARY", "Primaire"),
        ("SECONDARY", "Secondaire"),
        ("TERTIARY", "Tertiaire"),
    ] {
        let (age, temp) = (format!("{prefix}_AGE"), format!("{prefix}_TEMP"));
        let Some(temp) = r.unit(&temp, CELSIUS)? else {
            continue;
        };
        let duration: Option<Days> = r.unit(&age, &["days", "day"])?;
        if let Some(duration) = duration.filter(|d| d.value() > 0.0) {
            steps.push(FermentationStep {
                name: name.to_owned(),
                temp,
                duration,
            });
        }
    }
    Ok(steps)
}

/// Bloc `EQUIPMENT`, ou à défaut le seul volume avant ébullition de la recette.
fn equipment(r: &Elem<'_, '_>) -> Result<Option<SourceEquipment>, ImportError> {
    let recipe_boil_volume: Option<Liters> = r.unit("BOIL_SIZE", LITERS)?;
    let Some(e) = r.child("EQUIPMENT") else {
        return Ok(recipe_boil_volume.map(|v| SourceEquipment {
            boil_volume: Some(v),
            trub_loss: None,
            dead_space: None,
            evaporation: None,
        }));
    };
    let boil_volume = e.unit("BOIL_SIZE", LITERS)?.or(recipe_boil_volume);
    // `EVAP_RATE` : % du volume avant ébullition, par heure.
    let evaporation: Option<LitersPerHour> = match (boil_volume, e.peek("EVAP_RATE")) {
        (Some(v), Some(_)) => e
            .unit::<Percent>("EVAP_RATE", PERCENT)?
            .map(|rate| e.convert("EVAP_RATE", clean(v.value() * rate.value() / 100.0)))
            .transpose()?,
        _ => None,
    };
    Ok(Some(SourceEquipment {
        boil_volume,
        trub_loss: e.unit("TRUB_CHILLER_LOSS", LITERS)?,
        dead_space: e.unit("LAUTER_DEADSPACE", LITERS)?,
        evaporation,
    }))
}
