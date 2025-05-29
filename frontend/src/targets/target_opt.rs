use bf::instructions::Instr;
use bf::ir::Ir;

pub trait Target {
    type InstrFormat;

    fn from_ir(ir: Ir) -> String;

    fn format_instr(instr: Instr) -> Self::InstrFormat;
}
