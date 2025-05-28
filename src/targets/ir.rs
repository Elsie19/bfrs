use super::target_opt::Target;

pub struct Ir {}

impl Target for Ir {
    type InstrFormat = ();

    fn from_ir(ir: crate::parse::Ir) -> String {
        format!("{:#?}", ir)
    }

    fn format_instr(_instr: crate::parse::Instr) -> Self::InstrFormat {}
}
