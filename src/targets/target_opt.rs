use crate::parse::{Instr, Ir};

pub trait Target {
    type InstrFormat;

    fn from_ir(ir: Ir) -> String;

    fn format_instr(instr: Instr) -> Self::InstrFormat;
}
