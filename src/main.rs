mod args;
mod machine;
mod parse;
mod targets;

use std::fs;

use args::{Args, Target as CompTarget};
use clap::Parser;
use parse::{Ir, OptimizationPasses};
use targets::{c::C, ir::Ir as TargetIr, qbe::Qbe, target_opt::Target};

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let mut ir: Ir = fs::read_to_string(args.file)?.parse()?;

    ir.optimize(args.opt_level);

    println!(
        "{}",
        match args.target {
            CompTarget::C => C::from_ir(ir),
            CompTarget::Native => Qbe::from_ir(ir),
            CompTarget::Ir => TargetIr::from_ir(ir),
            CompTarget::JavaScript => unimplemented!(),
        }
    );

    Ok(())
}
