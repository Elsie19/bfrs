use std::path::PathBuf;

use clap::{Parser, ValueEnum};

use crate::parse::OptLevel;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[arg(short, long, value_enum, default_value_t = Target::Native)]
    pub target: Target,

    #[arg(short, long, value_enum, default_value_t = OptLevel::Basic)]
    pub opt_level: OptLevel,

    pub file: PathBuf,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum Target {
    Native,
    C,
    JavaScript,
    Ir,
}
