use super::target_opt::Target;
use crate::{instructions::Instr, ir::Ir as BfIr};

pub struct Ir {}

impl Target for Ir {
    type InstrFormat = ();

    fn from_ir(ir: BfIr) -> String {
        format!("{:#?}", ir)
    }

    fn format_instr(_instr: Instr) -> Self::InstrFormat {}
}
