# ADR-0006 — Wi-Fi + MQTT pour les appareils

- **Statut** : Acceptée
- **Date** : 2026-11-28
- **Décideur** : Fabien
- **Source** : `docs/analyse-migration.md` §2.6 [DÉCIDÉ sauf objection] — aucune objection en
  interview ; MCU ESP32-C6 confirmé (`docs/spec.md` I4)

## Contexte

Le nœud capteur de fermentation, l'iSpindel puis le contrôleur HERMS doivent échanger avec le
serveur : télémétrie, état, détection de mise hors ligne, et pour le HERMS consignes et
programmes. Le choix de radio et de
protocole conditionne le firmware, l'infrastructure et la sécurité réseau.

Faits vérifiés au moment de la décision :

- esp-radio fournit en `no_std` le Wi-Fi, le BLE, ESP-NOW et le 802.15.4 ;
- **la coexistence 802.15.4 + Wi-Fi n'est pas possible actuellement dans esp-radio** ;
- la seule pile Zigbee en Rust (`zigbee-rs`, tierce) est de maturité inconnue ;
- l'iSpindel sait publier en MQTT ;
- le homelab dispose de VLAN Omada et peut héberger un broker.

## Options étudiées

| Option | Pour | Contre |
|---|---|---|
| **A. Wi-Fi + HTTP** (l'appareil interroge le serveur) | Pas de broker | Polling ; pas de détection native de déconnexion ; le serveur doit être joignable pour toute commande |
| **B. Wi-Fi + MQTT** (Mosquitto) | Pub/sub ; l'iSpindel publie déjà en MQTT ; LWT = détection de mise hors ligne ; messages retenus (dernier état) ; ACL par appareil ; outillage de diagnostic (`mosquitto_sub`) | Un service de plus (broker) ; TLS sur microcontrôleur |
| **C. Zigbee / Thread (802.15.4)** | Faible consommation, maillage | Pile Rust immature ; pas de coexistence avec le Wi-Fi dans esp-radio ; passerelle à ajouter |
| **D. ESP-NOW vers une passerelle** | Pas de dépendance à l'AP | Passerelle à concevoir ; pas de sécurité de transport standard ; iSpindel incompatible |
| **E. BLE** | Faible consommation | Portée ; passerelle nécessaire |

## Décision

**Option B : Wi-Fi + MQTT**, broker Mosquitto auto-hébergé, en TLS, avec un identifiant
et une ACL par appareil (ADR-0009). Topics versionnés `brewlab/v1/{device_id}/…`. Charge utile
JSON en v1 (lisible au diagnostic), passage à postcard/CBOR possible plus tard sans changer les
topics.

Zigbee devient un **projet d'apprentissage séparé**, sur un capteur secondaire, hors du chemin
de mesure et de régulation.

## Conséquences

- Mosquitto est ajouté au `docker-compose` (TLS, `password_file`, `acl_file`).
- Le contrat MQTT (topics, QoS, retain, commandes idempotentes) est versionné dans
  `brew-proto` et documenté dans `docs/protocol.md` ; golden files en CI (ADR-0004).
- TLS sur ESP32-C6 en `no_std` : bibliothèque à choisir et à valider sur banc
  ([À VÉRIFIER — M5] : `esp-mbedtls` ou `embedded-tls`, mémoire disponible, vérification du
  certificat du broker).
- Le JSON coûte de la RAM et de la bande passante ; acceptable aux cadences prévues (télémétrie
  toutes les 30 s).
- Une panne de Mosquitto ne coupe que l'observation (et, en phase 2, le pilotage à distance) :
  la fermentation est régulée par le STC-1000 (ADR-0011), le HERMS en local (ADR-0002).
- Le Wi-Fi exclut le 802.15.4 sur le même ESP32-C6 tant que la coexistence n'est pas prise en
  charge ; l'ESP32-C6 garde cette porte ouverte pour plus tard.
