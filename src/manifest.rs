use anyhow::{Context, Result};
use clap::Parser;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{MAIN_SEPARATOR, Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser)]
#[command(version, about = "Génère un manifest JSON avec SHA-256")]
struct Args {
    #[arg(short, long, default_value = ".")]
    dir: PathBuf,

    #[arg(long)]
    game_id: String,

    #[arg(long)]
    name: String,

    #[arg(long = "pkg-version", default_value = "1.0.0")]
    pkg_version: String,

    #[arg(long)]
    executable_linux: Option<String>,

    #[arg(long)]
    executable_windows: Option<String>,

    #[arg(short, long, default_value = "manifest.json")]
    output: PathBuf,
}

#[derive(Serialize)]
struct FileEntry {
    path: String,
    size: u64,
    sha256: String,
}

#[derive(Serialize)]
struct Manifest {
    game_id: String,
    name: String,
    version: String,
    executable_linux: Option<String>,
    executable_windows: Option<String>,
    files: Vec<FileEntry>,
    sha256: String,
}

fn digest_vers_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn sha256_fichier(chemin: &Path) -> Result<String> {
    let fichier = File::open(chemin)
        .with_context(|| format!("Impossible d'ouvrir '{}'", chemin.display()))?;
    let mut lecteur = BufReader::new(fichier);
    let mut hasher = Sha256::new();
    let mut tampon = [0u8; 8192];

    loop {
        let lus = lecteur
            .read(&mut tampon)
            .with_context(|| format!("Impossible de lire '{}'", chemin.display()))?;
        if lus == 0 {
            break;
        }
        hasher.update(&tampon[..lus]);
    }

    Ok(digest_vers_hex(&hasher.finalize()))
}

fn chemin_relatif_portable(racine: &Path, cible: &Path) -> Result<String> {
    let rel = cible.strip_prefix(racine).with_context(|| {
        format!(
            "'{}' n'est pas dans '{}'",
            cible.display(),
            racine.display()
        )
    })?;

    let mut parties = Vec::new();
    for composant in rel.components() {
        let texte = composant.as_os_str().to_string_lossy();
        if !texte.is_empty() && texte != "." {
            parties.push(texte.replace(MAIN_SEPARATOR, "/"));
        }
    }

    Ok(parties.join("/"))
}

fn sha256_global(files: &[FileEntry]) -> String {
    let mut hasher = Sha256::new();
    for f in files {
        hasher.update(f.path.as_bytes());
        hasher.update(b":");
        hasher.update(f.sha256.as_bytes());
        hasher.update(b"\n");
    }
    digest_vers_hex(&hasher.finalize())
}

pub fn cli() -> Result<()> {
    let args = Args::parse();

    let racine = fs::canonicalize(&args.dir)
        .with_context(|| format!("Dossier introuvable : '{}'", args.dir.display()))?;

    let sortie_absolue = if args.output.is_absolute() {
        args.output.clone()
    } else {
        std::env::current_dir()?.join(&args.output)
    };
    let canon_sortie = fs::canonicalize(&sortie_absolue).ok();

    let mut files = Vec::new();

    for entry in WalkDir::new(&racine).follow_links(false) {
        let entry = entry.with_context(|| "Erreur lors du parcours du dossier")?;
        if !entry.file_type().is_file() {
            continue;
        }

        let chemin_courant = entry.path();
        if let Some(ref sortie) = canon_sortie {
            if let Ok(canon_courant) = fs::canonicalize(chemin_courant) {
                if &canon_courant == sortie {
                    continue;
                }
            }
        }

        let rel_path = chemin_relatif_portable(&racine, chemin_courant)?;
        let size = entry
            .metadata()
            .with_context(|| format!("Métadonnées impossibles : '{}'", chemin_courant.display()))?
            .len();
        let sha256 = sha256_fichier(chemin_courant)?;

        files.push(FileEntry {
            path: rel_path,
            size,
            sha256,
        });
    }

    files.sort_by(|a, b| a.path.cmp(&b.path));
    let global_sha = sha256_global(&files);

    let manifest = Manifest {
        game_id: args.game_id,
        name: args.name,
        version: args.pkg_version,
        executable_linux: args.executable_linux,
        executable_windows: args.executable_windows,
        files,
        sha256: global_sha,
    };

    let json = serde_json::to_string_pretty(&manifest)?;
    fs::write(&args.output, format!("{}\n", json))
        .with_context(|| format!("Écriture impossible : '{}'", args.output.display()))?;

    Ok(())
}
