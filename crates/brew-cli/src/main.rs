//! Outil en ligne de commande : import, calculs, provisioning d'appareil, entrées
//! Mosquitto. Ne flashe jamais un appareil.

mod import;

use std::process::ExitCode;

const USAGE: &str = "usage : brew-cli import --dry-run <recette.xml> [complément.json]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.split_first() {
        Some((cmd, rest)) if cmd == "import" => import::run(rest),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
