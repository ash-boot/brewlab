# ADR-0002 — Régulation et sécurités locales sur le contrôleur HERMS

- **Statut** : Acceptée (portée réduite au HERMS par ADR-0011, 2026-12-06)
- **Date** : 2026-11-28
- **Décideur** : Fabien
- **Source** : `docs/analyse-migration.md` §2.2 [DÉCIDÉ] ; `docs/spec.md` §10

## Contexte

Le contrôleur HERMS pilote une résistance de plusieurs kW en 230 V et une pompe pendant un
empâtage de deux à trois heures. Sur cette durée, les pannes suivantes sont plausibles :

- coupure ou saturation du Wi-Fi ;
- redémarrage du broker MQTT ou du serveur (mise à jour, panne du nœud Proxmox) ;
- latence réseau variable.

Il faut décider où tournent la boucle de régulation et les sécurités.

La fermentation n'est pas concernée : elle est régulée par un STC-1000, hors Brewlab
(ADR-0011).

## Options étudiées

| Option | Description | Pour | Contre |
|---|---|---|---|
| **A. Régulation sur le serveur** | Le contrôleur n'est qu'une carte d'E/S distante | Firmware minimal | Une panne réseau laisse une résistance dans son dernier état, sans contrôle. Inacceptable |
| **B. Régulation locale, séquencement par le serveur** | PID sur le contrôleur, passage d'un palier au suivant décidé par le serveur | Firmware plus simple que C | Panne serveur = palier figé |
| **C. Régulation, sécurités et exécution du programme en local** | Le serveur envoie des consignes et des programmes ; le contrôleur les valide, les persiste et les exécute seul | Aucune panne réseau ou serveur ne laisse une résistance sans contrôle ni n'arrête un empâtage | Firmware plus riche : exécuteur de programme, persistance, protocole de chargement |

## Décision

**Option C.** La régulation et les sécurités tournent sur le contrôleur. Le serveur n'envoie que
des **consignes** et des **programmes** (paliers d'empâtage issus du plan du lot). Une panne du
Wi-Fi, du broker ou du serveur ne doit ni interrompre un palier, ni laisser une résistance
chauffer sans contrôle.

## Conséquences

- **Firmware découpé par criticité** : la tâche de régulation (sondes, PID, sécurités, sorties)
  ne dépend jamais du réseau ; la tâche réseau peut bloquer ou perdre des points de télémétrie
  sans effet sur la régulation.
- **Persistance** du programme et de son avancement, pour reprendre après une coupure
  d'alimentation.
- **Même validation des deux côtés** : le contrôleur refuse une consigne ou un programme hors
  bornes avec la fonction de `brew-core` qu'utilise aussi le serveur (ADR-0001).
- **Le serveur observe et donne des ordres** : il ne connaît l'état réel que par l'état publié ;
  l'UI affiche l'âge de cette information et l'état hors ligne.
- **Protocole** : chargement de programme acquitté avec son hash, commandes idempotentes et
  expirables (spec §11.3, ADR à venir en M8).
- **Test structurant** : couper le Wi-Fi pendant un palier ne change rien (jalon M8).
- **Ce n'est pas la première barrière** : la régulation locale ne remplace pas les protections
  matérielles indépendantes du firmware (ADR-0008).
