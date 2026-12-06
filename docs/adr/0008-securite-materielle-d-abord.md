# ADR-0008 — La sécurité ne repose jamais sur le seul logiciel

- **Statut** : Acceptée (portée réduite au HERMS par ADR-0011, 2026-12-06)
- **Date** : 2026-11-28
- **Décideur** : Fabien
- **Source** : `docs/analyse-migration.md` §5.3 [DÉCIDÉ] ; `docs/spec.md` §10

## Contexte

Le HERMS pilote une résistance de plusieurs kW en 230 V, dans une cuve d'eau, avec une pompe,
dans un environnement humide. C'est le seul 230 V piloté par Brewlab : la fermentation est
régulée par un STC-1000, hors Brewlab (ADR-0011).

Dangers principaux : surchauffe, chauffe à sec, SSR collé (un SSR défaillant reste le plus
souvent **fermé**), défaut d'isolement, électrocution, incendie.

Le firmware est écrit par Claude Code (ADR-0010) et Fabien ne le relit pas ligne à ligne. Même
relu, un logiciel peut être faux, planter, se bloquer, ou recevoir une consigne aberrante.
Un composant (SSR, sonde) peut lâcher sans que le logiciel le voie.

## Options étudiées

| Option | Description | Évaluation |
|---|---|---|
| **A. Sécurités logicielles seules** | Bornes, watchdog logiciel, détection de défaut de sonde, revues de code | Un seul mode commun de défaillance (le firmware) ; ne couvre pas un SSR collé. Rejetée |
| **B. Logiciel principal, matériel en secours partiel** | Thermostat de sécurité, le reste en logiciel | Laisse des dangers (chauffe à sec, défaut d'isolement) sans barrière indépendante. Rejetée |
| **C. Barrière matérielle d'abord, logiciel en deuxième barrière** | Chaque danger couvert par une protection qui agit même si le firmware est faux, planté ou malveillant ; le logiciel apporte la qualité de régulation et une deuxième barrière | Coût et temps de conception supérieurs ; validation par essais obligatoire. Retenue |

## Décision

**Option C.** Toute situation dangereuse est couverte par une protection **matérielle**
indépendante du firmware. Le logiciel est la deuxième barrière, pas la première.

**Barrières matérielles** :

- thermostat à réarmement manuel sur la HLT ;
- contacteur en amont du SSR ;
- détection de niveau d'eau (anti-chauffe à sec) ;
- détecteur de débit sur la pompe ;
- watchdog matériel ;
- différentiel 30 mA, mise à la terre de la cuve, boîtier IP adapté, séparation physique basse
  tension / 230 V ;
- buzzer et coupure locale : **une alarme de sécurité ne dépend jamais d'une notification**.

**Barrières logicielles** :

- consignes validées et bornées sur le contrôleur (ex. HLT > 85 °C refusée), avec la même
  fonction de `brew-core` que côté serveur ;
- programme et consigne persistés en flash (reprise après coupure).

**Méthode de validation** (par Fabien) :

1. **Analyse de risques écrite avant le câblage** (`docs/safety/analyse-risques.md`) : pour
   chaque danger, cause, conséquence, barrière matérielle, barrière logicielle, test de
   vérification. Rédigée par Claude, relue et validée par Fabien.
2. **Schéma de puissance 230 V conçu et validé par Fabien**, indépendamment du code (référence
   NF C 15-100).
3. **Validation par l'essai plutôt que par la lecture du code** : essais d'injection de défauts
   sur banc, réalisés à la main et consignés (`docs/safety/essais/`) — firmware planté, sonde
   débranchée / en court-circuit / aberrante, pertes réseau, consigne hors bornes, SSR forcé
   fermé, cuve vide, pompe arrêtée.
4. Validation en simulation (`brew-sim`) avant tout matériel ; banc avec LED à la place des
   relais ; premier essai en puissance sur charge résistive surveillée, cuve pleine, en
   présence.
5. **Aucune mise en service en puissance sans que l'ensemble des essais soit passé et consigné.**

## Conséquences

- Les jalons M7 à M9 sont des **portes** : M9 ne commence la mise en puissance qu'après
  validation de l'analyse de risques et du schéma (M7) et passage de tous les essais (M8, M9).
- Le code de sécurité (`brew-core/src/safety/`, `firmware/*/src/safety/`) a un régime propre :
  toute modification impose la mise à jour de la note de conception et de l'analyse de risques,
  une revue par le sous-agent `safety-reviewer`, et de rejouer les essais concernés avant tout
  nouveau flash d'un contrôleur relié à la puissance (ADR-0010).
- Coût matériel supplémentaire (thermostat, contacteur, détecteurs) assumé.
- L'interface doit refléter ces principes : une alarme affichée dans la PWA n'est jamais
  présentée comme la protection (design system §8.21.6).
