// mod first_cli;
mod manifest;

// use first_cli::cli;
use manifest::cli;

fn main() -> anyhow::Result<()> {
    cli()
}
