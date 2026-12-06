# ADR-0011 — Fermentation observée, pas régulée

- **Statut** : Acceptée
- **Date** : 2026-12-06
- **Décideur** : Fabien
- **Source** : `docs/spec.md` I25, I26, I30, §8
- **Modifie** : ADR-0002 et ADR-0008, désormais limitées au HERMS

## Contexte

La spec v1.0 prévoyait un contrôleur de fermentation ESP32 qui régulait une chambre-frigo
(compresseur, ceinture chauffante) : cascade PID, profils exécutés en local, mode dégradé,
boîtier de puissance 230 V, analyse de risques, jalons M5 à M7.

Le matériel a changé : la fermentation se fait dans un Brewbuilt X3 inox, refroidi par un groupe
glycol Jointech G20 et régulé par un STC-1000. Le groupe protège son compresseur, le STC-1000
tient la consigne à ±0,5 °C, et l'ensemble fonctionne sans Brewlab. Le frigo ne sert plus qu'à
carbonater en fût.

Une régulation maison n'améliorerait pas la bière de façon perceptible. Ses seuls gains
seraient l'automatisation des changements d'étape et le pilotage à distance, pour un coût
élevé : la régulation, le protocole de commandes, le 230 V et les essais de sécurité.

## Options étudiées

| Option | Pour | Contre |
|---|---|---|
| **A. Remplacer le STC-1000 par un contrôleur Brewlab** (pompe glycol, ceinture) | Profils et changements d'étape automatiques, pilotage à distance | Régulation, 230 V, analyse de risques et essais pour un gain de qualité négligeable ; retarde le remplacement de Brewfather |
| **B. Garder le STC-1000, Brewlab observe et guide** | Aucun actionneur, aucun risque matériel ; valeur dès le premier brassin ; la régulation est développée une seule fois, pour le HERMS | Changements d'étape manuels ; une panne du STC-1000 n'est vue que par l'alarme d'écart |
| **C. Ne rien suivre automatiquement** | Rien à développer | Perd la courbe, les alarmes et la comparaison des lots |

## Décision

**Option B.**

- Le STC-1000 régule ; Brewlab ne commande aucun actionneur de fermentation.
- Brewlab mesure (iSpindel + sonde DS18B20 dans le doigt de gant, via un nœud capteur ESP32-C6
  en lecture seule) et compare au **plan de fermentation**, évalué par le serveur.
- Quand une condition de fin de segment est atteinte, le serveur notifie (« Régler le STC-1000
  à X °C ») ; le plan n'avance qu'à la confirmation de Fabien.
- Un écart à la consigne du plan, une sonde en défaut ou un capteur muet déclenchent une
  alarme de priorité Moyenne, notifiée (ADR-0012).
- Le frigo de carbonatation n'est ni piloté ni surveillé.

## Conséquences

- **ADR-0002** (régulation locale) et **ADR-0008** (sécurité matérielle d'abord) ne concernent
  plus que le HERMS.
- La décision I5 (densité évaluée par le contrôleur) est abandonnée : une panne du serveur ne
  fait perdre que des notifications, ce qui ne justifie pas d'évaluer en local.
- Les notifications suffisent pour les alarmes de fermentation : elles portent sur la qualité
  de la bière, pas sur la sécurité.
- Le protocole MQTT de la phase 1 ne contient que des messages publiés par les appareils ;
  `cmd` et `ack` arrivent avec le HERMS (M8).
- Le PID, l'exécuteur de programme, `brew-sim` et `safety/` arrivent avec le HERMS (M7). Le
  nœud capteur rode l'outillage embarqué (embassy, Wi-Fi, MQTT TLS, provisioning) sans risque.
- Inconvénient accepté : le HERMS sera le premier contrôleur à commander des actionneurs. Le
  banc avec des LED (M8) et la simulation (M7) restent des étapes obligatoires.
- Réversible : si un second fermenteur partage le groupe glycol, ou si les réglages manuels
  deviennent pénibles, un contrôleur de pompes glycol pourra être ajouté par une nouvelle ADR,
  avec le STC-1000 conservé comme barrière indépendante.
