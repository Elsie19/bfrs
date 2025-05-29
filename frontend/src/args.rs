use std::path::PathBuf;

use clap::{Parser, ValueEnum};

use bf::opt::OptLevel;

#[derive(Debug, PartialEq, Eq, Clone, Copy, ValueEnum)]
pub enum OptLevelFront {
    /// All optimizations applied.
    Aggressive,
    /// Single pass optimizations.
    Peephole,
    /// Basic optimizations, such as removing beginning loop comments.
    Basic,
}

impl Into<OptLevel> for OptLevelFront {
    fn into(self) -> OptLevel {
        match self {
            Self::Basic => OptLevel::Basic,
            Self::Peephole => OptLevel::Peephole,
            Self::Aggressive => OptLevel::Aggressive,
        }
    }
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[arg(short, long, value_enum, default_value_t = Target::Native)]
    pub target: Target,

    #[arg(short, long, value_enum, default_value_t = OptLevelFront::Basic)]
    pub opt_level: OptLevelFront,

    pub file: PathBuf,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum Target {
    Native,
    C,
    Ir,
}
