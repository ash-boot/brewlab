# ADR-0009 — Sécurité réseau : VLAN IoT, MQTT TLS avec ACL par appareil, aucune exposition publique

- **Statut** : Acceptée
- **Date** : 2026-11-28
- **Décideur** : Fabien
- **Source** : `docs/analyse-migration.md` §7 [DÉCIDÉ] ; §6.2 (accès par VPN)

## Contexte

En phase 2, Brewlab pilote la résistance du HERMS en 230 V. Un attaquant capable d'envoyer une
commande pourrait, au mieux, ruiner un brassin, au pire solliciter les protections matérielles
(ADR-0008). En phase 1, un appareil compromis peut fausser la télémétrie d'un lot. Les
appareils sont des microcontrôleurs sans mise à jour automatique, avec des secrets lisibles en
flash (ADR-0005).

L'infrastructure existante : VLAN Omada, Traefik interne (`*.internal.danrez.fr`) et externe,
Authentik, CrowdSec, WireGuard. Principe « données souveraines ».

## Options étudiées

| Sujet | Options | Retenue |
|---|---|---|
| Placement des appareils | LAN principal / VLAN IoT isolé | VLAN IoT, sortie limitée au broker |
| Transport MQTT | en clair sur le VLAN / TLS | TLS |
| Identité des appareils | identifiant MQTT partagé / un identifiant et une ACL par appareil | Par appareil |
| Accès hors domicile | exposition par le Traefik externe derrière Authentik / VPN WireGuard | VPN |

## Décision

- Appareils dans un **VLAN IoT isolé**, ne parlant **qu'au broker MQTT** (règles de pare-feu
  Omada : pas d'accès Internet, pas d'accès au LAN, hormis le broker et le serveur NTP).
- **MQTT en TLS**, **un identifiant et une ACL par appareil** : chaque appareil ne publie que
  sur ses propres topics ; seul le contrôleur HERMS lit ses commandes (`docs/spec.md` §11.3).
- **Aucune exposition publique** du système : ni l'API, ni la PWA, ni le broker ne sont routés
  par le Traefik externe. Accès hors domicile par WireGuard.

## Conséquences

- Les notifications arrivent hors domicile sans exposition : elles transitent par le service de
  push d'Apple (Web Push), initié par le serveur.
- Un appareil compromis ne peut publier que sur ses propres topics ; il ne peut pas commander un
  autre appareil. Un test d'ACL fait partie de la vérification du jalon M5.
- Le serveur NTP (SNTP pour l'horodatage des appareils) doit être accessible depuis le VLAN
  IoT, sinon les points de télémétrie sont abandonnés (spec §8.4).
- Les règles de pare-feu et les ACL Mosquitto sont versionnées dans `deploy/` (sans secret) et
  font partie de la revue `security-reviewer`.
- Défense en profondeur côté application : CSP stricte, cookies `HttpOnly; Secure;
  SameSite=Strict`, contrôle d'`Origin` (spec §13). Le VPN n'est pas une raison d'alléger
  l'authentification.
- L'iSpindel, publié en MQTT, est placé dans le même VLAN IoT avec son propre identifiant.
