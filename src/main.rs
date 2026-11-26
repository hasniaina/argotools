use std::env;
use std::fs;
use std::process;

struct Config {
    action: String,
    cible: String,
}

impl Config {
    fn construire(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("Usage : <creer|supprimer> <nom_fichier>");
        }

        let action = args[1].clone();
        let cible = args[2].clone();
        Ok(Config { action, cible })
    }
}

fn executer(config: Config) -> Result<(), std::io::Error> {
    match config.action.as_str() {
        "creer" => {
            fs::write(&config.cible, "Manifest par CLI\n");
        }
        "supprimer" => {
            fs::remove_file(&config.cible);
            println!("Fichier effacé avec succes : {}", &config.cible);
        }
        _ => {
            println!("Action inconnue\n + -> Usage : <creer|supprimer> <nom_fichier>");
            process::exit(1);
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::construire(&args).unwrap_or_else(|err| {
        eprintln!("Erreur lors de l'execution : {}", err);
        process::exit(1);
    });

    if let Err(e) = executer(config) {
        eprintln!("Erreur système : {}", e);
        process::exit(1);
    };
}
