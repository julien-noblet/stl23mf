# stl23mf Development & Architecture Guidelines

Directives, invariants géométriques et règles de workflow pour le développement de `stl23mf` (outil de conversion et réparation de maillages STL / 3MF en Rust).

## 1. Invariants Géométriques & Parsing E/S (STL & 3MF)

- **Robustesse du Parsing STL** :
  - Accepter indifféremment les fins de ligne CRLF et LF, ainsi que les variations de casse dans les mots-clés ASCII (`VERTEX`, `FACET NORMAL`, `ENDFACET`).
  - Tolérer la notation scientifique (`1e-5`, `2.5E+2`) et les octets/espaces de padding en fin de fichier.
  - Rejeter strictement toute coordonnée flottante non finie (`NaN`, `Inf`) dès la désérialisation pour éviter toute contamination géométrique.
- **Résolution des Composants & Assemblages 3MF** :
  - Tolérer les préfixes d'espaces de noms XML (ex: `<m:mesh>`, `<m:vertices>`, `<m:triangle>`) en se basant sur le nom local (`local_name()`).
  - Supporter aussi bien les balises auto-fermantes (`<vertex ... />`) que les balises explicites (`<vertex ...></vertex>`).
  - Normaliser les séparateurs de chemin Windows (`\`) en slashes (`/`) lors de l'extraction des fichiers du package ZIP.
  - Valider strictement les index de sommets référencés par les triangles par rapport à la table des sommets.
  - Les fichiers 3MF peuvent définir des objets hiérarchiques contenant des `<components>` référençant d'autres `<object>` via `objectid`.
  - Toujours résoudre les composants de façon récursive avec détection de cycle.
  - Appliquer les matrices de transformation affines (`transform` : 12 flottants représentant une matrice 4x3 row-major) sur les éléments `<component>` et `<build><item>` pour positionner correctement les sommets résolus.
- **Garde-fous Algorithmiques de Réparation & Rendu** :
  - **Bouche-trous (Ear-clipping)** : toujours borner le nombre d'itérations (`loop_count <= max_ear_iterations`) et vérifier la non-nullité de l'aire de projection pour éviter les boucles infinies sur contours auto-intersectants.
  - **Remesh Voxel** : bypasser les maillages 2D/plats (épaisseur nulle sur un axe) et plafonner le nombre total de cellules de grille (`nx * ny * nz <= MAX_VOXEL_CELLS`) pour prévenir les saturations mémoire (OOM).
  - **Rendu & Caméra** : garantir une échelle strictement positive et finie lors du calcul de la bounding box pour les maillages dégénérés ou plats.
- **Garde-fous Maillages Vides (Empty Meshes)** :
  - Un maillage sans sommet ou sans triangle (`total_edges == 0` ou `triangle_count == 0`) ne doit **jamais** entrer dans une boucle d'escalade de réparation ou de simplification.
  - Sortir/bypasser immédiatement avec un avertissement explicite dès le chargement ou l'évaluation initiale si un maillage est vide.
- **Santé du Maillage & Calcul de Pénalités (MeshHealth)** :
  - Dans `is_strictly_better` et les sélections de rollback, les maillages vides sont disqualifiés d'office et ne doivent jamais remporter de départage.
  - Ne jamais afficher l'entier brut non signé maximal (`usize::MAX` / `18446744073709551615`) dans les logs utilisateur ; formater la métrique en `"disqualified"` ou `"infinite"`.

## 2. Environnement & Outillage (Nix & Cargo)

- **Devenv & Nix Flake** :
  - Le dépôt utilise `devenv.nix` pour l'environnement de développement (toolchain Rust, Clippy, rustfmt, rust-analyzer, git-hooks) et `flake.nix` pour le build (`nix build`).
  - Exécuter les commandes dans l'environnement `devenv` :
    ```bash
    devenv shell -- check
    devenv shell -- test
    ```
- **Optimisation des commandes CLI** :
  - Respecter la convention RTK en préfixant les commandes shell (`rtk cargo test`, `rtk git status`).

## 3. Spécifications & Workflow OpenSpec

- Toute évolution des algorithmes de réparation, des formats d'E/S ou des options CLI doit suivre les conventions OpenSpec présentes dans `.agents/skills/openspec-*` et synchroniser les deltas de spécifications dans `openspec/`.
