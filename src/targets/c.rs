use super::target_opt::Target;
use crate::parse::Instr;

pub struct C {}

impl Target for C {
    type InstrFormat = String;

    fn from_ir(ir: crate::parse::Ir) -> String {
        format!(
            "#define _GNU_SOURCE
#include <stdio.h>
#include <string.h>

int main(void) {{
char mem[{}] = {{0}};
{}
int p = {};
{}}}",
            ir.tape_size.clone(),
            Self::emit_prelude(&ir.prelude),
            ir.pointer.clone(),
            ir.into_iter().map(Self::format_instr).collect::<String>()
        )
    }

    fn format_instr(instr: crate::parse::Instr) -> Self::InstrFormat {
        match instr {
            Instr::Comment(comment) => format!("// {comment}\n"),
            Instr::Inc(x) => format!("mem[p] += {x};\n"),
            Instr::Dec(x) => format!("mem[p] -= {x};\n"),
            Instr::IncPtr(x) => format!("p += {x};\n"),
            Instr::DecPtr(x) => format!("p -= {x};\n"),
            Instr::SetPtr(x) => format!("p = {x};\n"),
            Instr::Output => "putchar(mem[p]);\n".to_string(),
            Instr::Input => "mem[p] = getchar();\n".to_string(),
            Instr::Clear => "mem[p] = 0;\n".to_string(),
            Instr::Jmp(jmp) => format!(
                "while(mem[p]) {{\n{}}}\n",
                jmp.iter()
                    .map(|x| Self::format_instr(x.clone()))
                    .collect::<String>()
            ),
            Instr::Copy(offset) => format!("mem[p+{offset}] += mem[p];\n"),
            Instr::ScanLeft => {
                "p -= (long)((void *)(mem + p) - memrchr(mem, 0, p + 1));\n".to_string()
            }
            Instr::ScanRight => {
                "p += (long)(memchr(mem + p, 0, sizeof(mem)) - (void *)(mem + p));\n".to_string()
            }
        }
    }
}

impl C {
    pub fn emit_prelude(prelude: &[u8]) -> String {
        if prelude.is_empty() {
            return String::new();
        }

        let array = prelude
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<String>>();
        format!(
            "static const char init[{}] = {{{}}};\nmemcpy(mem, init, sizeof(init));\n",
            prelude.len(),
            array.join(", ")
        )
    }
}
