# ADR-0003 — Monorepo, workspaces Cargo séparés pour les firmwares

- **Statut** : Acceptée
- **Date** : 2026-11-28
- **Décideur** : Fabien
- **Source** : `docs/analyse-migration.md` §2.3 [DÉCIDÉ]

## Contexte

Le code Rust vise des cibles incompatibles entre elles :

| Cible | Triple | `std` | Particularités |
|---|---|---|---|
| Serveur, CLI | `x86_64-unknown-linux-gnu` | oui | tokio, sqlx |
| PWA | `wasm32-unknown-unknown` | oui (restreint) | Leptos, `opt-level = "z"` |
| Firmwares | `riscv32imac-unknown-none-elf` (ESP32-C6) | non | esp-hal, embassy, `panic = "abort"`, linker script, runner `espflash` |

Les crates partagées (`brew-core`, `brew-proto`) doivent compiler pour toutes ces cibles.

Dans un workspace Cargo unique, **les features des dépendances sont unifiées** : si le
serveur active `serde/std`, le firmware hérite de `std` et ne compile plus. Profils de
compilation (`[profile]`), `.cargo/config.toml` (cible, runner, linker) et `rust-toolchain.toml`
sont aussi des réglages de workspace, pas de crate.

Il faut aussi que les versions logicielles, matérielles (KiCad) et documentaires restent
cohérentes entre elles.

## Options étudiées

| Option | Pour | Contre |
|---|---|---|
| **A. Plusieurs dépôts** (serveur, firmware, crates partagées publiées) | Isolation totale | Versionner et publier les crates partagées ; un changement de protocole = trois PR coordonnées ; cohérence logiciel / matériel / doc difficile |
| **B. Monorepo, un seul workspace Cargo** | Simple ; un `Cargo.lock` | Unification des features `std` / `no_std` ; une seule toolchain et une seule config de cible pour tout |
| **C. Monorepo, plusieurs workspaces** | Un seul historique et une seule PR pour un changement de protocole ; chaque firmware a sa toolchain, sa cible, ses profils et son `Cargo.lock` | Plusieurs `Cargo.lock` ; versions de dépendances non partagées entre workspaces ; CI à filtrer par chemin |

## Décision

**Option C : un seul dépôt git, plusieurs workspaces Cargo.**

- Workspace racine : crates partagées, serveur, CLI, frontend.
- Un workspace par firmware (`firmware/sensor-node`, `firmware/herms-controller`), **exclu**
  du workspace racine (`exclude = ["firmware/*"]`), avec son propre `rust-toolchain.toml`,
  son `.cargo/config.toml` et son `Cargo.lock`.
- Les firmwares dépendent des crates partagées **par chemin relatif**
  (`brew-core = { path = "../../crates/brew-core", default-features = false }`).

## Conséquences

- Un changement de `brew-core` ou `brew-proto` doit être **compilé pour le firmware** dans la
  même PR : la CI lance le build firmware dès qu'un fichier de `crates/brew-core/` ou
  `crates/brew-proto/` change, pas seulement `firmware/`.
- Les crates partagées sont `no_std` par défaut ; `std` est une feature opt-in. Clippy et les
  tests les vérifient sous les deux configurations.
- `[workspace.dependencies]` ne s'applique qu'au workspace racine ; les versions communes avec
  les firmwares (`serde`, `heapless`…) sont alignées à la main et contrôlées par `cargo deny`
  lancé dans chaque workspace.
- `cargo test` à la racine ne compile pas les firmwares : la commande de vérification complète
  est documentée dans `CLAUDE.md` (et `firmware/CLAUDE.md`).
- `hardware/` (KiCad), `docs/` et `deploy/` vivent dans le même historique : une révision de
  carte, son firmware et sa doc se retrouvent par tag (ADR-0004).
- Arborescence de référence : `docs/analyse-migration.md` §2.4.
