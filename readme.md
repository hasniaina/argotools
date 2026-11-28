# Argotools

Argotools est un outil en ligne de commande écrit en Rust qui analyse un dossier et produit un manifest JSON décrivant son contenu.

Il est notamment utile pour préparer une distribution de jeu ou de logiciel : chaque fichier reçoit sa taille et son empreinte SHA-256, tandis qu'une empreinte globale permet de détecter les changements dans le paquet.

## Fonctionnalités

- Parcourt récursivement un dossier.
- Ignore les liens symboliques.
- Calcule le SHA-256 de chaque fichier.
- Trie les fichiers par chemin relatif portable (`/` comme séparateur).
- Calcule un SHA-256 global à partir des chemins et empreintes des fichiers.
- Enregistre les informations dans un fichier JSON lisible.
- Permet d'indiquer les exécutables Linux et Windows.

## Prérequis

- Rust et Cargo avec une chaîne de compilation compatible avec l'édition Rust 2024.

## Installation

Depuis la racine du projet :

```bash
cargo build --release
```

Le binaire est généré dans `target/release/argotools`.

Pour lancer directement le programme sans construire une version optimisée :

```bash
cargo run -- [OPTIONS]
```

## Utilisation

```bash
argotools --dir <DOSSIER> --game-id <IDENTIFIANT> --name <NOM> [OPTIONS]
```

Avec Cargo :

```bash
cargo run -- --dir <DOSSIER> --game-id <IDENTIFIANT> --name <NOM> [OPTIONS]
```

Les options suivantes sont disponibles :

| Option | Description | Valeur par défaut |
|---|---|---|
| `-d`, `--dir <DIR>` | Dossier à analyser | `.` |
| `--game-id <GAME_ID>` | Identifiant stable du paquet | Requis |
| `--name <NAME>` | Nom lisible du paquet | Requis |
| `--pkg-version <PKG_VERSION>` | Version du paquet | `1.0.0` |
| `--executable-linux <EXECUTABLE_LINUX>` | Chemin relatif de l'exécutable Linux | Aucun |
| `--executable-windows <EXECUTABLE_WINDOWS>` | Chemin relatif de l'exécutable Windows | Aucun |
| `-o`, `--output <OUTPUT>` | Chemin du fichier JSON produit | `manifest.json` |
| `-h`, `--help` | Affiche l'aide | |
| `-V`, `--version` | Affiche la version d'Argotools | |

## Exemple

Pour générer un manifest à partir du dossier de test fourni :

```bash
cargo run -- \
  --dir test/Pilot-test \
  --game-id local_pilot_icon \
  --name Pilot_test \
  --pkg-version 1.0.0 \
  --executable-linux run.sh \
  --output manifest.json
```

Cette commande produit un fichier `manifest.json` contenant notamment :

```json
{
  "game_id": "local_pilot_icon",
  "name": "Pilot_test",
  "version": "1.0.0",
  "executable_linux": "run.sh",
  "executable_windows": null,
  "files": [
    {
      "path": "run.sh",
      "size": 31,
      "sha256": "e079fdfcdf4fbbc7d974e4c9ec ..."
    }
  ],
  "sha256": "1009ab33b9ec24fb621768fc1665105381b07fdc..."
}
```

Le contenu réel dépend du dossier analysé. Pour éviter les empreintes tronquées, utilisez toujours le manifest généré directement par Argotools.

Le fichier de sortie est exclu du manifest lorsqu'il est déjà présent dans le dossier analysé.

## Format du manifest

- `game_id` : identifiant du jeu ou du paquet.
- `name` : nom d'affichage.
- `version` : version fournie avec `--pkg-version`.
- `executable_linux` : exécutable Linux facultatif.
- `executable_windows` : exécutable Windows facultatif.
- `files` : liste triée des fichiers trouvés.
  - `path` : chemin relatif au dossier analysé.
  - `size` : taille en octets.
  - `sha256` : empreinte SHA-256 du fichier.
- `sha256` : empreinte globale calculée à partir de chaque paire `path:sha256`.

Les valeurs SHA-256 sont représentées en minuscules sur 64 caractères hexadécimaux.

## Vérification d'un paquet

Le manifest permet de vérifier qu'un fichier n'a pas été modifié :

1. Rechercher son chemin dans le tableau `files`.
2. Comparer sa taille avec `size`.
3. Calculer son SHA-256 localement et le comparer avec `sha256`.

La recherche des modifications peut être automatisée par un lanceur, un gestionnaire de mises à jour ou un outil d'intégration continue.