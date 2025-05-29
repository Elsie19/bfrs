use super::target_opt::Target;
use crate::parse::Instr;
use genco::{
    prelude::*,
    tokens::{ItemStr, from_fn, static_literal},
};

pub struct C {}

impl Target for C {
    type InstrFormat = ();

    fn from_ir(ir: crate::parse::Ir) -> String {
        let mut string = String::from("#define _GNU_SOURCE\n");
        // TODO: Add _GNU_SOURCE
        let printf = &c::include_system("stdio.h", "printf");
        let memchr = &c::include_system("string.h", "memchr");
        let memrchr = &c::include_system("string.h", "memrchr");
        let memcpy = &c::include_system("string.h", "memcpy");

        let tape_size = ir.tape_size;
        let prelude = ir.prelude.clone();
        let pointer_start = ir.pointer;
        let escaped_string = format!("\"{}\"", ir.machine.escaped_string_once());

        let mut tokens = c::Tokens::new();

        if ir.machine.complete {
            quote_in! { tokens =>
                int main(void) {
                    $printf("%s", $escaped_string);
                    return 0;
                }
            };
            return tokens.to_file_string().unwrap().trim_end().to_string();
        }

        quote_in! { tokens =>
            int main(void) {
                char mem[$tape_size] = {0};
                $(if !prelude.is_empty() {
                    static const char init[$tape_size] = {$(for n in prelude join (, ) => $n)};
                    $memcpy(mem, init, sizeof(init));
                })
                $(if ir.machine.stdout.is_some() {
                    $printf("%s", $escaped_string);
                })
                int p = $(pointer_start);

                $({
                    let mut body = c::Tokens::new();
                    Self::emit_instrs(&mut body, ir.into_iter().collect());
                    body
                })
            }
        };

        string.push_str(tokens.to_file_string().expect("OOPS").trim_end());

        string
    }

    fn format_instr(_instr: crate::parse::Instr) -> Self::InstrFormat {}
}

impl C {
    fn emit_instrs(tokens: &mut c::Tokens, body: Vec<Instr>) {
        let putchar = &c::include_system("stdio.h", "putchar");
        let getchar = &c::include_system("stdio.h", "getchar");
        for instr in body {
            match instr {
                Instr::Inc(x) => quote_in!(*tokens => mem[p] += $x;$['\r']),
                Instr::Dec(x) => quote_in!(*tokens => mem[p] -= $x;$['\r']),
                Instr::IncPtr(x) => quote_in!(*tokens => p += $x;$['\r']),
                Instr::DecPtr(x) => quote_in!(*tokens => p -= $x;$['\r']),
                Instr::SetPtr(x) => quote_in!(*tokens => p = $x;$['\r']),
                Instr::Output => quote_in!(*tokens => $putchar(mem[p]);$['\r']),
                Instr::Input => quote_in!(*tokens => mem[p] = $getchar();$['\r']),
                Instr::Clear => quote_in!(*tokens => mem[p] = 0;$['\r']),
                Instr::Copy(offset) => quote_in!(*tokens => mem[p + $offset] += mem[p];$['\r']),
                Instr::ScanLeft => {
                    quote_in!(*tokens => p -= (long)((void *)(mem + p) - memrchr(mem, 0, p + 1));$['\r'])
                }
                Instr::ScanRight => {
                    quote_in!(*tokens => p += (long)(memchr(mem + p, 0, sizeof(mem)) - (void *)(mem + p));$['\r'])
                }
                Instr::Comment(_) => (),
                Instr::Jmp(nested) => {
                    quote_in!(*tokens => while (mem[p]) {$['\r']
                        $({
                            let mut inner = c::Tokens::new();
                            Self::emit_instrs(&mut inner, nested);
                            inner
                        })
                    }$['\r']);
                }
            }
        }
    }
}

fn comment(s: impl Into<ItemStr> + Copy) -> impl FormatInto<genco::lang::C> + Copy {
    from_fn(move |tokens| {
        let s = s.into();
        quote_in!(*tokens => $(static_literal("/*")), #s, $(static_literal("*/")));
    })
}
