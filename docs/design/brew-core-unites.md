# `brew-core` : unités et conversions — note de conception

- **Statut** : Validée (2026-12-06) ; révision du 2026-12-06 à valider (types ajoutés, voir « Révision »)
- **Jalon** : M1
- **Références** : spec §0, §3.2, §6, §15 (M1) ; ADR-0001, ADR-0003

## Responsabilités

| Fait | Ne fait pas |
|---|---|
| Newtypes des unités canoniques (§0), construits seulement à partir de valeurs valides | Plausibilité métier (OG 1,300 « improbable ») : avertissements de `brew-domain` / `brew-import` |
| Conversions d'affichage : SG ↔ °P, °C ↔ °F, bar ↔ psi, L ↔ gal US, EBC ↔ SRM | Formatage, arrondi, séparateur décimal : frontend (design system §8.4) |
| Compiler en `no_std` sans allocation (firmwares) | Calculs de brassage (§6) : `brew-domain::calc` |
| Sérialisation `serde` en nombre nu (feature `serde`) | Détection de défaut de sonde : M5 ; PID et bornes : M7 |

## Interfaces

Un type par unité, valeur `f64`. `f64` plutôt que `f32` : le critère de M1 est 1e-6 et les
cibles ESP32-C6 n'ont pas de FPU, donc `f32` n'y serait pas plus rapide à précision utile.

| Type | Unité | Domaine accepté par `new` |
|---|---|---|
| `Sg` | densité relative | 0,980 – 1,200 |
| `Plato` | °P | image exacte de l'intervalle `Sg` (≈ −5,26 – 43,91) |
| `Celsius` / `Fahrenheit` | °C / °F | ≥ zéro absolu, ≤ 1 000 °C |
| `Bar` / `Psi` | pression relative | −1 bar – 100 bar |
| `Liters`, `Kilograms`, `Grams`, `Milliliters` | | ≥ 0 |
| `Minutes` | | ≥ 0 |
| `Ebc` / `Srm` | couleur | ≥ 0 |
| `Ibu`, `MgPerL`, `Co2Volumes` | | ≥ 0 |
| `Percent` | % (alpha, rendement, atténuation, ABV, concentration) | 0 – 100 |
| `Ph` | | 0 – 14 |
| `Days`, `Count` | jours ; nombre d'unités (fractionnaire) | ≥ 0 |
| `LitersPerHour`, `LitersPerKg`, `JoulesPerKgKelvin` | évaporation ; absorption du grain ; capacité thermique | ≥ 0 |

```rust
impl Sg {
    pub fn new(v: f64) -> Result<Sg, UnitError>;   // refuse NaN, ±∞ et hors domaine
    pub fn value(self) -> f64;
    pub fn to_plato(self) -> Plato;
}
impl Plato { pub fn to_sg(self) -> Sg; }
impl Celsius { pub fn to_fahrenheit(self) -> Fahrenheit; }   // idem pour chaque paire

pub enum UnitError { NotFinite, OutOfRange { min: f64, max: f64 } }
```

- Tous `Copy`, `PartialEq`, `PartialOrd`, `Debug`. Pas d'`Eq` ni d'`Ord` (flottants).
- Pas d'opérateurs arithmétiques génériques : `brew-domain` ajoute ceux dont il a besoin
  (somme de masses, écart de température) quand il en a besoin.
- `serde` : `Serialize` en nombre, `Deserialize` via `new` ; un JSON hors domaine est refusé
  à la lecture.

### Formules

| Conversion | Formule | Inverse |
|---|---|---|
| SG → °P | ASBC : `−616,868 + 1111,14·SG − 630,272·SG² + 135,997·SG³` | Newton sur ce polynôme (pas l'approximation usuelle `SG = 1 + P/(258,6 − …)`, qui n'en est pas l'inverse exact) |
| °C ↔ °F | `F = C × 9/5 + 32` | exacte |
| bar ↔ psi | `1 bar = 14,503 773 773 psi` | exacte |
| L ↔ gal US | `1 gal = 3,785 411 784 L` | exacte |
| EBC ↔ SRM | `EBC = SRM × 1,97` | exacte |

Newton : départ sur l'approximation usuelle, au plus 8 itérations, arrêt à |Δ| < 1e-12. Le
polynôme est strictement croissant sur le domaine (dérivée > 0), donc la convergence est
garantie. Aucun appel à `libm` : les formules n'utilisent que `+ − × ÷`.

## Flux

```
JSON / saisie ──new()──▶ Sg ──to_plato()──▶ Plato ──value()──▶ affichage
                  │
                  └─ Err(UnitError) ──▶ 422 (API) / avertissement (import)
```

## Cas de panne

| Panne | Détection | Comportement attendu | Test |
|---|---|---|---|
| NaN ou infini (calcul amont, JSON) | `new` | `Err(NotFinite)` | unitaire |
| Valeur hors domaine (SG 10,67 au lieu de 1,067) | `new` | `Err(OutOfRange)` | unitaire |
| Newton ne converge pas | nombre d'itérations | impossible sur le domaine (fonction monotone) ; vérifié par la propriété aller-retour | propriété |

## Tests

| Propriété (proptest) | Critère |
|---|---|
| SG → °P → SG, SG ∈ domaine | écart ≤ 1e-6 |
| °P → SG → °P, °P ∈ domaine | écart ≤ 1e-6 |
| °C → °F → °C sur −50 … 150 °C | écart ≤ 1e-6 |
| idem bar ↔ psi, L ↔ gal, EBC ↔ SRM | écart ≤ 1e-6 |
| `new` sur flottant quelconque | jamais de panique ; `Ok` ⇔ fini et dans le domaine |

Points de référence : 1,000 → 0 °P ; 1,040 → 10,0 °P (±0,05) ; 0 °C → 32 °F ; 100 °C → 212 °F.
Build `no_std` vérifié par la CI (clippy `no_std`, ADR-0003). Dépendances : `serde` (optionnelle,
sans `std`), `proptest` (dev).

## Questions ouvertes

Aucune : les domaines du tableau sont une proposition, à corriger si une valeur réelle
en sort (FG d'une bière très sèche, par exemple).

## Révision (2026-12-06, à valider)

La revue de code a montré qu'un `f64` nu dans le modèle (alpha, pH, jours…) laissait passer
NaN : sérialisé en `null`, il rendait illisible le JSON d'une version (ADR-0014). Tout nombre
du modèle passe désormais par un type de ce tableau ; d'où les sept types ajoutés
(`Percent` à `JoulesPerKgKelvin`), sans conversion.
