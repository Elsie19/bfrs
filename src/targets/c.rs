use super::target_opt::Target;
use crate::parse::Instr;

pub struct C {}

impl Target for C {
    fn from_ir(ir: crate::parse::Ir) -> String {
        format!(
            "#include <stdio.h>
int main(void) {{
char mem[65536] = {{0}};
int p = 0;
{}
}}",
            ir.into_iter()
                .map(Self::format_instr)
                .collect::<Vec<_>>()
                .join("")
        )
    }

    fn format_instr(instr: crate::parse::Instr) -> String {
        match instr {
            Instr::Inc(x) => format!("mem[p] += {x};\n"),
            Instr::Dec(x) => format!("mem[p] -= {x};\n"),
            Instr::IncPtr(x) => format!("p += {x};\n"),
            Instr::DecPtr(x) => format!("p -= {x};\n"),
            Instr::Output => "putchar(mem[p]);\n".to_string(),
            Instr::Input => "mem[p] = getchar();\n".to_string(),
            Instr::Jmp(jmp) => format!(
                "while(mem[p]) {{\n{}}}\n",
                jmp.iter()
                    .map(|x| Self::format_instr(x.clone()))
                    .collect::<Vec<_>>()
                    .join("")
            ),
        }
    }
}
