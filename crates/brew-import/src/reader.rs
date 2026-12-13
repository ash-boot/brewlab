//! Lecture d'un élément XML : chemin pour les erreurs, unités, champs non repris.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};

use brew_core::UnitError;
use brew_domain::model::import::ImportWarning;
use roxmltree::{Node, NodeId};

use crate::ImportError;

/// Longueur de l'exemple donné pour un champ ignoré.
const SAMPLE_LEN: usize = 60;

/// Champs lus. Les autres sont signalés : rien ne disparaît en silence (ADR-0016, règle 7).
pub(crate) type Used = RefCell<HashSet<NodeId>>;

#[derive(Clone)]
pub(crate) struct Elem<'a, 'input> {
    node: Node<'a, 'input>,
    path: String,
    used: &'a Used,
}

impl<'a, 'input> Elem<'a, 'input> {
    pub fn new(node: Node<'a, 'input>, path: String, used: &'a Used) -> Self {
        Self { node, path, used }
    }

    /// Chemin d'un champ de cet élément.
    pub fn path(&self, field: &str) -> String {
        format!("{}/{field}", self.path)
    }

    pub fn child(&self, name: &str) -> Option<Self> {
        let node = self.find(name)?;
        Some(Self::new(node, self.path(name), self.used))
    }

    /// Éléments `container/item`, numérotés dans l'ordre du fichier.
    pub fn list(&self, container: &str, item: &str) -> Vec<Self> {
        let Some(parent) = self.child(container) else {
            return Vec::new();
        };
        parent
            .node
            .children()
            .filter(|n| n.has_tag_name(item))
            .enumerate()
            .map(|(i, n)| Self::new(n, parent.path(&format!("{item}[{i}]")), self.used))
            .collect()
    }

    /// Texte du champ ; absent ou vide → `None`. Le champ est considéré comme lu.
    pub fn text(&self, name: &str) -> Option<String> {
        let node = self.find(name)?;
        self.used.borrow_mut().insert(node.id());
        content(node)
    }

    /// Texte du champ sans le considérer comme lu.
    pub fn peek(&self, name: &str) -> Option<String> {
        content(self.find(name)?)
    }

    pub fn required(&self, name: &str) -> Result<String, ImportError> {
        self.text(name).ok_or_else(|| self.missing(name))
    }

    pub fn missing(&self, name: &str) -> ImportError {
        ImportError::MissingField {
            path: self.path(name),
        }
    }

    pub fn invalid(&self, name: &str, value: &str, reason: impl core::fmt::Display) -> ImportError {
        ImportError::invalid(self.path(name), value, reason)
    }

    /// Nombre et son unité en suffixe (vide si absente), non vérifiée.
    pub fn measure(&self, name: &str) -> Result<Option<(f64, String)>, ImportError> {
        let Some(text) = self.text(name) else {
            return Ok(None);
        };
        split_measure(&text)
            .map(|(v, unit)| Some((v, unit.to_owned())))
            .ok_or_else(|| self.invalid(name, &text, "nombre illisible"))
    }

    /// Nombre dont l'unité, si elle est écrite, est l'une de `units`.
    pub fn number(&self, name: &str, units: &[&str]) -> Result<Option<f64>, ImportError> {
        match self.measure(name)? {
            None => Ok(None),
            Some((v, unit))
                if unit.is_empty() || units.iter().any(|u| u.eq_ignore_ascii_case(&unit)) =>
            {
                Ok(Some(v))
            }
            Some((v, unit)) => Err(self.invalid(
                name,
                &format!("{v} {unit}"),
                format_args!("unité « {unit} » inattendue"),
            )),
        }
    }

    /// Nombre converti dans son type d'unité, domaine vérifié.
    pub fn unit<T>(&self, name: &str, units: &[&str]) -> Result<Option<T>, ImportError>
    where
        T: TryFrom<f64, Error = UnitError>,
    {
        self.number(name, units)?
            .map(|v| self.convert(name, v))
            .transpose()
    }

    pub fn required_unit<T>(&self, name: &str, units: &[&str]) -> Result<T, ImportError>
    where
        T: TryFrom<f64, Error = UnitError>,
    {
        self.unit(name, units)?.ok_or_else(|| self.missing(name))
    }

    pub fn convert<T>(&self, name: &str, v: f64) -> Result<T, ImportError>
    where
        T: TryFrom<f64, Error = UnitError>,
    {
        T::try_from(v).map_err(|e| self.invalid(name, &v.to_string(), e))
    }

    /// Booléen BeerXML, insensible à la casse ; absent → `None`.
    pub fn flag(&self, name: &str) -> Result<Option<bool>, ImportError> {
        match self.text(name) {
            None => Ok(None),
            Some(t) if t.eq_ignore_ascii_case("true") => Ok(Some(true)),
            Some(t) if t.eq_ignore_ascii_case("false") => Ok(Some(false)),
            Some(t) => Err(self.invalid(name, &t, "TRUE ou FALSE attendu")),
        }
    }

    /// Un élément propre à Brewfather est présent.
    pub fn has_tag_prefix(&self, prefix: &str) -> bool {
        self.node
            .descendants()
            .any(|n| n.is_element() && n.tag_name().name().starts_with(prefix))
    }

    /// Champs renseignés et non lus, regroupés par chemin sans indice.
    pub fn ignored(&self) -> Vec<ImportWarning> {
        let used = self.used.borrow();
        let mut fields: BTreeMap<String, (u32, String)> = BTreeMap::new();
        for n in self.node.descendants() {
            let leaf = n.is_element() && !n.children().any(|c| c.is_element());
            if !leaf || n == self.node || used.contains(&n.id()) {
                continue;
            }
            let Some(text) = content(n) else { continue };
            let mut names: Vec<&str> = n
                .ancestors()
                .take_while(|a| *a != self.node)
                .map(|a| a.tag_name().name())
                .collect();
            names.reverse();
            let entry = fields
                .entry(names.join("/"))
                .or_insert_with(|| (0, text.chars().take(SAMPLE_LEN).collect()));
            entry.0 += 1;
        }
        fields
            .into_iter()
            .map(|(path, (count, sample))| ImportWarning::IgnoredField {
                path,
                count,
                sample,
            })
            .collect()
    }

    fn find(&self, name: &str) -> Option<Node<'a, 'input>> {
        self.node.children().find(|n| n.has_tag_name(name))
    }
}

fn content(node: Node<'_, '_>) -> Option<String> {
    let text: String = node.children().filter_map(|c| c.text()).collect();
    // `&#13;` échappe à la normalisation faite au décodage.
    let text = crate::decode::newlines(&text);
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Sépare « 7.22 % » en (7.22, "%"). `None` si le texte ne commence pas par un nombre.
pub(crate) fn split_measure(text: &str) -> Option<(f64, &str)> {
    let text = text.trim();
    let bytes = text.as_bytes();
    let mut end = 0;
    while let Some(&b) = bytes.get(end) {
        let exponent = matches!(b, b'e' | b'E')
            && end > 0
            && matches!(
                bytes.get(end + 1),
                Some(c) if c.is_ascii_digit() || matches!(c, b'+' | b'-')
            );
        if !(b.is_ascii_digit() || matches!(b, b'.' | b'+' | b'-') || exponent) {
            break;
        }
        end += 1;
    }
    let value: f64 = text[..end].parse().ok()?;
    let unit = text[end..].trim();
    // « 1,5 » : virgule décimale, refusée plutôt que lue « 1 ».
    (value.is_finite() && !unit.starts_with([',', '.'])).then_some((value, unit))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesures() {
        for (texte, attendu) in [
            ("22", Some((22.0, ""))),
            ("7.22 %", Some((7.22, "%"))),
            ("1.067 SG", Some((1.067, "SG"))),
            ("6EBC", Some((6.0, "EBC"))),
            ("1e-3", Some((0.001, ""))),
            (" 0.5 items ", Some((0.5, "items"))),
            ("-2 C", Some((-2.0, "C"))),
            ("1,5", None),
            ("NaN", None),
            ("inf", None),
            ("", None),
            ("abc", None),
            ("1e999", None),
        ] {
            assert_eq!(split_measure(texte), attendu, "{texte:?}");
        }
    }
}
