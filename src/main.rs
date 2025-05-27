mod args;
mod parse;
mod targets;

use std::fs;

use args::{Args, Target as CompTarget};
use clap::Parser;
use parse::{Ir, OptimizationPasses};
use targets::{c::C, target_opt::Target};

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let mut ir: Ir = fs::read_to_string(args.file)?.parse()?;

    ir.strip_beginning_bracket_comments();

    println!(
        "{}",
        match args.target {
            CompTarget::C => C::from_ir(ir),
            CompTarget::Native => unimplemented!(),
            CompTarget::JavaScript => unimplemented!(),
        }
    );

    Ok(())
}
