use crate::tokenize::Mode;
use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[arg(short, long)]
    pub input: Option<PathBuf>,

    #[arg(short, long, default_value_t = 2)]
    pub order: usize,

    #[arg(short, long, default_value_t = 200)]
    pub length: usize,

    #[arg(short, long, value_enum, default_value_t = Mode::Word)]
    pub mode: Mode,
}
