# Firmwares

Un workspace Cargo par firmware (ADR-0003) : sa toolchain, sa cible (`riscv32imac`), son
`Cargo.lock`. Les commandes se lancent depuis le dossier du firmware.

- Vérification : `scripts/verify.sh firmware` depuis la racine (fmt, clippy, build release,
  `cargo deny`).
- Build seul : `cargo build --release` dans `firmware/<nom>/`.
- **Flash : jamais par Claude.** `cargo run`, `espflash` et `probe-rs` sont bloqués ; Fabien
  flashe à la main (ADR-0010).
- Crates `esp-*` épinglées en version exacte (`=x.y.z`) : les mettre à jour est une PR dédiée,
  avec build et essai sur banc (ADR-0004).
- Aucun secret dans le binaire : identifiants Wi-Fi et MQTT dans une partition de données
  écrite à l'installation (ADR-0005). Sans configuration valide, mode sûr : aucune tentative
  réseau.
- `brew-core` et `brew-proto` sont importés sans `std` : toute modification de ces crates
  se compile aussi ici (la CI le fait).
- Code de sécurité (`src/safety/`, phase 2) : note de conception, analyse de risques et
  essais avant tout flash d'un appareil relié à la puissance (ADR-0008).
