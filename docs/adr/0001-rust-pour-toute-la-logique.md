# ADR-0001 — Rust pour toute la logique

- **Statut** : Acceptée
- **Date** : 2026-11-28
- **Décideur** : Fabien
- **Source** : `docs/analyse-migration.md` §2.1 [DÉCIDÉ]
- **Remplace** : le choix antérieur de Go pour la partie recettes/stock

## Contexte

Brewlab couvre quatre environnements d'exécution :

1. un serveur (API, base, MQTT, notifications) dans le homelab ;
2. une PWA utilisée sur iPhone et PC ;
3. un CLI d'administration (import, provisioning des appareils) ;
4. des firmwares ESP32 : un nœud capteur (phase 1), puis le contrôleur HERMS, qui régule des
   actionneurs en 230 V (phase 2).

Plusieurs règles doivent être **identiques** à plusieurs endroits :

- les bornes de sécurité d'une consigne (ex. HLT > 85 °C refusée) sont vérifiées par le
  serveur avant envoi **et** par le contrôleur avant acceptation ;
- les conversions d'unités et les calculs (ABV, IBU, OG, température de frappe) servent au
  serveur et à la PWA (recalcul en direct) ;
- les messages MQTT sont produits d'un côté et lus de l'autre.

Écrire ces règles deux fois, dans deux langages, crée exactement les divergences que
Brewson montrait (ABV calculé seulement côté frontend). Pour les bornes de sécurité, une
divergence est un risque matériel.

Le code est écrit par Claude Code (ADR-0010). Fabien ne relit pas chaque ligne : le langage
doit donc détecter le plus d'erreurs possible à la compilation (unités, états, absence de
valeur).

## Options étudiées

| Option | Pour | Contre |
|---|---|---|
| **A. Go (serveur) + TypeScript (PWA) + C/C++ ESP-IDF (firmware)** | Écosystèmes mûrs ; ESP-IDF est la référence d'Espressif ; Go était le choix antérieur | Trois langages ; règles de sécurité et calculs dupliqués ; C/C++ sans sûreté mémoire sur le code qui pilote du 230 V |
| **B. Go (serveur) + Rust (firmware)** | Go simple côté serveur ; sûreté mémoire côté firmware | Bornes et protocole écrits deux fois (Go et Rust) ; frontend toujours dans un troisième langage |
| **C. Rust partout (serveur, CLI, PWA en wasm, firmware)** | Crates `no_std` partagées entre les 4 cibles ; newtypes d'unités et `enum` exhaustifs vérifiés par le compilateur ; sûreté mémoire sur le firmware | Écosystème embarqué plus jeune (voir Conséquences) ; une cible wasm en plus ; compilation plus lente |
| **D. Rust (serveur) + C/C++ (firmware)** | Firmware sur l'outillage officiel | Le partage de code cède exactement là où il compte le plus : les bornes de sécurité |

## Décision

**Option C : Rust pour toute la logique** — serveur, CLI, frontend (Leptos, wasm32) et
firmwares (esp-hal + embassy).

Exception assumée : le **service worker** de la PWA reste en JavaScript écrit à la main
(~100 lignes). Il ne contient aucune règle métier (précache de l'app shell, mise à jour
contrôlée), et l'écrire en wasm n'apporterait que de la complexité.

Le critère décisif est le partage de crates `no_std` :

- `brew-core` : unités, détection de défaut de sonde ; en phase 2, PID, exécuteur de programme,
  **bornes de sécurité** ;
- `brew-proto` : messages et topics MQTT, `PROTOCOL_VERSION`.

Ces deux crates sont compilées à la fois pour l'hôte, pour le wasm et pour le RISC-V de
l'ESP32-C6.

## Conséquences

**Positives**

- Une borne de sécurité est une seule fonction, testée une fois et exécutée par le serveur et
  par le contrôleur.
- Un changement de message MQTT casse la compilation des deux côtés, plutôt qu'à l'exécution.
- Les unités sont des types (`Celsius`, `Sg`, `Bar`) : mélanger °C et °F, ou SG et °P, ne
  compile pas.
- Une seule chaîne d'outils à maîtriser (cargo, clippy, cargo-deny), une seule CI.

**Négatives et mesures**

- **esp-hal 1.0** (30/10/2025) ne stabilise que l'initialisation, GPIO/UART/SPI/I2C et
  `time`. Le reste (dont le Wi-Fi via esp-radio) est derrière la feature `unstable`.
  → Crates `esp-*` épinglées en version exacte (ADR-0004), montées de version délibérées.
- **OTA et secure boot** : maturité de l'outillage Rust non confirmée.
  → Flash USB en v1 ; sujets reportés et suivis en [À VÉRIFIER].
- **Frontend en wasm** : taille du bundle et courbe d'apprentissage de Leptos.
  → Budget de taille fixé dans la spec (§14) ; graphiques confiés à uPlot (JS) via
  `wasm-bindgen`, plutôt qu'à une bibliothèque Rust immature.
- **Incompatibilités hôte / embarqué** (features, profils de compilation).
  → Traitées par des workspaces séparés (ADR-0003).
- L'ancien choix de Go est abandonné : aucun code Go n'est conservé.
