//! A stupidly optimized Brainfuck compiler targeting native and C code generation.

/// Parse user arguments.
mod args;
/// Internal Brainfuck interpreter.
mod machine;
/// Parse Brainfuck.
mod parse;
/// Output targets.
mod targets;

use std::fs::{self, File};
use std::io::Write;

use args::{Args, Target as CompTarget};
use clap::Parser;
use cmd_lib::run_cmd;
use parse::{Ir, OptimizationPasses};
use targets::{c::C, ir::Ir as TargetIr, qbe::Qbe, target_opt::Target};

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let mut ir: Ir = fs::read_to_string(args.file.clone())?.parse()?;

    let prog_name = args.file.file_stem().unwrap().to_str().unwrap();

    ir.optimize(args.opt_level);

    let platform_ir = match args.target {
        CompTarget::C => C::from_ir(ir),
        CompTarget::Native => Qbe::from_ir(ir),
        CompTarget::Ir => TargetIr::from_ir(ir),
    };

    match args.target {
        CompTarget::C => {
            let path = format!("{prog_name}.c");
            let mut output = File::create(path)?;
            write!(output, "{platform_ir}")?;
            run_cmd! {
                sh -c "gcc -Wextra -std=gnu11 -O0 $prog_name.c -o $prog_name";
                sh -c "rm -f $prog_name.c";
            }?;
        }
        CompTarget::Native => {
            let path = format!("{prog_name}.ssa");
            let mut output = File::create(path)?;
            write!(output, "{platform_ir}")?;
            run_cmd! {
                sh -c "qbe -o $prog_name.s $prog_name.ssa";
                sh -c "cc $prog_name.s -o $prog_name";
                sh -c "rm -f $prog_name.s $prog_name.ssa";
            }?;
        }
        CompTarget::Ir => unimplemented!(),
    };

    Ok(())
}
