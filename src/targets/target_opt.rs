use crate::parse::{Instr, Ir};

pub trait Target {
    fn from_ir(ir: Ir) -> String;

    fn format_instr(instr: Instr) -> String;
}
