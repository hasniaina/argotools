use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::process;

#[derive(Serialize, Deserialize)]
struct Manifest {
    game_id: String,
    name: String,
    version: String,
    executable_linux: String,
    executable_windows: String,
    files: Vec<Files>,
    sha256: String,
}
#[derive(Serialize, Deserialize)]
struct Files {
    path: String,
    size: String,
    sha256: String,
}

struct Config {
    action: String,
}

impl Config {
    fn construire(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 2 {
            return Err("Arguments manquants  \n-----: Usage :------ \n    <init>\n    <update>");
        }

        let action = args[1].clone();
        Ok(Config { action })
    }
}

fn execute(config: Config) -> Result<(), std::io::Error> {
    match config.action.as_str() {
        "init" => {
            println!("bien init");
        }
        "update" => {
            println!("bien update");
        }
        _ => {
            println!("pas d'arguments valide");
            process::exit(1);
        }
    }
    Ok(())
}

pub fn cli() {
    let inline_coommand: Vec<String> = env::args().collect();

    let config = Config::construire(&inline_coommand).unwrap_or_else(|err| {
        eprintln!("Error system : {}", err);
        process::exit(1);
    });

    if let Err(error) = execute(config) {
        eprintln!("Error system : {}", error);
        process::exit(1);
    }
}
