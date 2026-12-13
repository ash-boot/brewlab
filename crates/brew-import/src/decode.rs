//! Octets reçus → texte, et empreinte des octets bruts.

use sha2::{Digest, Sha256};

use crate::ImportError;

const BOM_UTF8: &[u8] = b"\xEF\xBB\xBF";

pub(crate) fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Décode selon le prologue XML : UTF-8 (par défaut) ou ISO-8859-1.
pub(crate) fn principal(bytes: &[u8]) -> Result<String, ImportError> {
    if bytes.starts_with(b"\xFF\xFE") || bytes.starts_with(b"\xFE\xFF") {
        return Err(ImportError::UnsupportedEncoding {
            encoding: "UTF-16".into(),
        });
    }
    let body = bytes.strip_prefix(BOM_UTF8).unwrap_or(bytes);
    match declared_encoding(body) {
        None => utf8(body),
        Some(e) if e.eq_ignore_ascii_case("utf-8") => utf8(body),
        // ISO-8859-1 : chaque octet est le point de code Unicode de même valeur.
        Some(e) if e.eq_ignore_ascii_case("iso-8859-1") => Ok(newlines(
            &body.iter().map(|&b| char::from(b)).collect::<String>(),
        )),
        Some(encoding) => Err(ImportError::UnsupportedEncoding { encoding }),
    }
}

/// Le JSON est toujours en UTF-8.
pub(crate) fn complement(bytes: &[u8]) -> Result<String, ImportError> {
    utf8(bytes.strip_prefix(BOM_UTF8).unwrap_or(bytes))
}

fn utf8(bytes: &[u8]) -> Result<String, ImportError> {
    core::str::from_utf8(bytes)
        .map(newlines)
        .map_err(|e| ImportError::Malformed {
            detail: format!("UTF-8 invalide à l'octet {}", e.valid_up_to()),
        })
}

pub(crate) fn newlines(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}

/// Valeur de `encoding` dans `<?xml … ?>`.
fn declared_encoding(body: &[u8]) -> Option<String> {
    let rest = body.strip_prefix(b"<?xml")?;
    let end = rest.windows(2).position(|w| w == b"?>")?;
    let prolog = core::str::from_utf8(&rest[..end]).ok()?;
    let after = prolog.split_once("encoding")?.1.trim_start();
    let after = after.strip_prefix('=')?.trim_start();
    let quote = after.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    after[1..].split(quote).next().map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_par_defaut_et_bom_retire() {
        assert_eq!(principal("<a>é</a>".as_bytes()).unwrap(), "<a>é</a>");
        assert_eq!(principal(b"\xEF\xBB\xBF<a/>").unwrap(), "<a/>");
    }

    #[test]
    fn latin1_selon_le_prologue() {
        let mut b = b"<?xml version='1.0' encoding='ISO-8859-1'?><a>".to_vec();
        b.extend(b"Bi\xE8re\r\n</a>");
        assert!(principal(&b).unwrap().ends_with("<a>Bière\n</a>"));
    }

    #[test]
    fn encodages_refuses() {
        for b in [
            &b"<?xml version=\"1.0\" encoding=\"windows-1252\"?><a/>"[..],
            &b"\xFF\xFE<\0"[..],
        ] {
            assert_eq!(
                principal(b).unwrap_err().code(),
                "import.unsupported_encoding"
            );
        }
    }

    #[test]
    fn utf8_invalide_refuse_sans_remplacement() {
        assert_eq!(
            principal(b"<a>\xE8</a>").unwrap_err().code(),
            "import.malformed"
        );
    }

    #[test]
    fn empreinte_des_octets() {
        assert_eq!(
            sha256(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}
