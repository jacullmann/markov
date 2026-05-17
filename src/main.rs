mod chain;
mod cli;
mod error;
mod tokenize;

use chain::Chain;
use clap::Parser;
use cli::Args;
use error::MarkovError;
use rand::rngs::StdRng;
use std::fs;
use std::process::ExitCode;
use tokenize::{join, tokenize};

const DEFAULT_CORPUS: &str = include_str!("../data/alice.txt");

fn main() -> ExitCode {
    let args = Args::parse();
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Args) -> Result<(), MarkovError> {
    let source = match &args.input {
        Some(path) => fs::read_to_string(path)?,
        None => DEFAULT_CORPUS.to_string(),
    };

    let tokens = tokenize(&source, args.mode);
    let chain = Chain::train(&tokens, args.order)?;

    let mut rng: StdRng = rand::make_rng();
    let generated = chain.generate(args.length, &mut rng);
    println!("{}", join(&generated, args.mode));

    Ok(())
}
