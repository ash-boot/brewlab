# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

# Brewson — Guide Claude Code

## Présentation

Application web de suivi de brassage personnel (mono-utilisateur), déployée en Docker dans un homelab.

- **Spec fonctionnelle** (stack, modèle de données, API, périmètre) → `SPEC.md`
- **Design UI/UX** (tokens, composants, comportements par état) → `design/DESIGN_SYSTEM.md`

---

## Backend

### Commandes courantes

```bash
cd backend

uv sync                                                        # Installer les dépendances
uv run uvicorn app.main:app --reload                           # Serveur de dev
uv run alembic revision --autogenerate -m "description"        # Nouvelle migration
uv run alembic upgrade head                                    # Appliquer les migrations
uv run pytest                                                  # Tests
uv run pytest -x -v tests/chemin/test_fichier.py               # Test ciblé
```

Tests : pytest + httpx (client ASGI, pas de serveur lancé).

### Conventions

- Tous les modèles SQLModel dans `app/models/` — une table = un fichier.
- Les schémas Pydantic de requête/réponse dans le même fichier que le modèle (suffixes `Create`, `Read`, `Update`).
- La logique métier dans `app/services/`, jamais dans les routeurs.
- Les routeurs dans `app/api/v1/` — un fichier par entité, inclus dans `app/api/v1/__init__.py`.
- Auth : JWT via `Depends(get_current_user)` sur toutes les routes sauf `/api/v1/setup` et `/api/v1/auth/login`.

### Variables d'environnement

| Variable | Défaut | Description |
|---|---|---|
| `DATABASE_URL` | `sqlite:///./brewson.db` | Chemin SQLite |
| `SECRET_KEY` | — | Clé JWT (obligatoire en prod) |
| `ACCESS_TOKEN_EXPIRE_MINUTES` | `1440` | Durée JWT (24h) |

Utiliser un fichier `.env` à la racine de `backend/` (non commité).

### Flux d'initialisation

1. Premier démarrage : aucun utilisateur en base → le frontend redirige vers `/setup`.
2. `POST /api/v1/setup` crée le compte unique (endpoint disponible une seule fois).
3. Ensuite : `POST /api/v1/auth/login` retourne un JWT Bearer, stocké côté client.

---

## Design system

**Lire `design/DESIGN_SYSTEM.md` avant toute tâche frontend.** Source de vérité pour les tokens CSS, composants, logique UI par état du lot, et anti-patterns.

Règles impératives :
- Aucune valeur de couleur, espacement, rayon ou typo en dur — tout passe par les tokens CSS.
- Les anti-patterns §12 sont des conditions d'arrêt : si une génération les contient, la recommencer.
- Ordre d'implémentation recommandé : voir §13 du design system (résumé ci-dessous).

### Ordre d'implémentation V1 (§13 DESIGN_SYSTEM)

1. Tokens CSS et thème dark/light — base technique.
2. Page `/demo` listant tous les tokens — terrain de validation visuelle.
3. Composant **Bottom sheet** — pièce centrale de l'interaction "mains mouillées".
4. Composant **Input numérique + quick increments** — utilisé partout.
5. Composant **FAB contextuel** — intégré au layout Dashboard.
6. Layout Dashboard avec Hero Batch et pager.
7. Page Library (liste des lots, badges, recherche).
8. Graphique de fermentation avec scrubbing tactile et event markers.
9. Tab bar basse et navigation en L.

---

## Frontend

### Commandes courantes

```bash
cd frontend

npm install       # Installer les dépendances
npm run dev       # Dev server (proxy API → localhost:8000)
npm run build     # Build production (adapter-static → frontend/build/)
npm run preview   # Preview du build
```

### Conventions

- Les appels API dans `src/lib/api/` — un fichier par entité (ex. `batches.ts`).
- Les stores Svelte dans `src/lib/stores/`.
- Les composants réutilisables dans `src/lib/components/`.
- Les routes SvelteKit dans `src/routes/`.
- Module de conversion d'unités : `src/lib/units.ts`.
- Proxy de dev vers `http://localhost:8000` configuré dans `vite.config.ts`.

### Polices

Inter et JetBrains Mono chargées depuis `static/fonts/` — **pas de CDN** (contrainte offline PWA). Les fichiers de police doivent être présents localement avant tout commit frontend.

### Icônes BatchEvent → Lucide

Correspondance canonique pour le graphique (couche HTML au-dessus du canvas) :

| Type | Icône Lucide |
|---|---|
| `DryHop` | `hop` |
| `ColdCrash` | `thermometer-snowflake` |
| `Racking` | `git-merge` |
| `Krausen` | `activity` |
| `Packaging` | `package` |
| `Tasting` | `wine` |
| `Other` | `circle-dot` |

---

## Décisions architecturales

- **BatchEvent ≠ Reading** : événements qualitatifs (DryHop, ColdCrash…) dans une table séparée, sans `value`/`unit`. Sur le graphique, affichés via une couche HTML positionnée au-dessus du canvas Chart.js (icônes Lucide alignées sur le timestamp) — pas via chartjs-plugin-annotation ni lignes verticales.
- **Toggle d'unités frontend-only** : conversion JS dans `src/lib/units.ts`, choix persisté en `localStorage`. Aucune logique de conversion backend — unités canoniques en base : SG, °C, bar, L. Pas de Pint.
- **Zone cible sans Recipe** : `target_og`/`target_fg` portés directement sur `Batch` pour afficher la zone cible dans le graphique dès la v1, sans entité Recipe.
- **Build statique servi par FastAPI** : `@sveltejs/adapter-static` génère `frontend/build/` ; FastAPI le sert via `StaticFiles` en prod sur le même port. En dev, frontend et backend tournent sur des ports séparés (proxy Vite).
- **SQLite WAL** : WAL mode activé pour les lectures concurrentes. Pas de migration PostgreSQL prévue en v1.
- **ABV** : calculé frontend uniquement, formule standard `(OG - FG) × 131.25`. Pas de champ `abv` en base.

---

Périmètre hors v1 → voir `SPEC.md` §8.

## Évolutions V1.1
Voir `backlog/BACKLOG_V1.1.md` pour les specs des features Process, Garde, Comparaison, Versioning.