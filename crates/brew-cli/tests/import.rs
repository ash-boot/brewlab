//! Scénario M2 : `brew-cli import --dry-run` sur chaque fixture. Les instantanés sont validés
//! par Fabien ; une différence signale un changement de lecture.

use std::process::{Command, Output};

fn import(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brew-cli"))
        .arg("import")
        .args(args)
        .current_dir(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/recipes"
        ))
        .output()
        .unwrap()
}

fn preview(files: &[&str]) -> String {
    let out = import(&[&["--dry-run"], files].concat());
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

const NEIPA: &str = "Brewfather_BeerXML_Neipasuperdelic_20261128.xml";
const NEIPA_JSON: &str = "Brewfather_BeerJSON_Neipasuperdelic_20261128.json";
const BLONDE: &str = "Brewfather_BeerXML_SampleBlondeAle_20261128.xml";
const BLONDE_JSON: &str = "Brewfather_BeerJSON_SampleBlondeAle_20261128.json";
const APA: &str = "Brewfather_BeerXML_AmericanPaleAle_20261128.xml";
const CITRA: &str = "citra_ipa.xml";

#[test]
fn neipa() {
    insta::assert_snapshot!(preview(&[NEIPA]));
}

#[test]
fn neipa_appariee() {
    insta::assert_snapshot!(preview(&[NEIPA, NEIPA_JSON]));
}

#[test]
fn blonde() {
    insta::assert_snapshot!(preview(&[BLONDE]));
}

#[test]
fn blonde_appariee() {
    insta::assert_snapshot!(preview(&[BLONDE, BLONDE_JSON]));
}

#[test]
fn apa() {
    insta::assert_snapshot!(preview(&[APA]));
}

#[test]
fn citra() {
    insta::assert_snapshot!(preview(&[CITRA]));
}

#[test]
fn refus_explique_sur_stderr() {
    for (args, attendu) in [
        (
            vec!["--dry-run", NEIPA, BLONDE_JSON],
            "import.pairing_mismatch",
        ),
        (vec!["--dry-run", NEIPA_JSON], "import.complement_only"),
        (vec!["--dry-run", "absent.xml"], "absent.xml"),
        (vec![NEIPA], "--dry-run"),
        (vec!["--dry-run"], "usage"),
    ] {
        let out = import(&args);
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(err.contains(attendu), "{args:?} : {err}");
    }
}
