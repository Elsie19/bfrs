use crate::instructions::Instr;

/// A brainfuck interpreter.
///
/// # Notes
/// This won't print anything for performance reasons.
/// The purpose of this interpreter is to precompute as much as possible for various backends.
#[derive(Clone)]
pub struct Machine {
    /// Pointer to machine.
    pub pointer: usize,
    /// Machine tape.
    pub tape: Box<[u8]>,
    /// Collected stdout, useful for programs that don't take input.
    pub stdout: Option<Vec<String>>,
    /// Is the program completely computable at compile-time?
    pub complete: bool,
}

impl Machine {
    /// Create a new machine with a tape size.
    pub fn new(length: usize) -> Self {
        Self {
            pointer: 0,
            tape: vec![0; length].into_boxed_slice(),
            stdout: None,
            complete: false,
        }
    }

    pub fn escaped_string(&self) -> String {
        let Some(ref stdout) = self.stdout else {
            return String::new();
        };

        stdout
            .concat()
            .chars()
            // We have to do it double to get the backslash escaped.
            .flat_map(|c| c.escape_default())
            .flat_map(|c| c.escape_default())
            .collect()
    }

    pub fn escaped_string_once(&self) -> String {
        let Some(ref stdout) = self.stdout else {
            return String::new();
        };

        stdout
            .concat()
            .chars()
            .flat_map(|c| c.escape_default())
            .collect()
    }

    pub fn escaped_string_once_c(&self) -> String {
        let Some(ref stdout) = self.stdout else {
            return String::new();
        };

        stdout
            .concat()
            .as_bytes()
            .iter()
            .map(|&b| match b {
                b'\n' => "\\n".into(),
                b'\r' => "\\r".into(),
                b'\t' => "\\t".into(),
                b'\\' => "\\\\".into(),
                b'\'' => "\\\'".into(),
                b'"' => "\\\"".into(),
                0x20..=0x7E => (b as char).to_string(),
                _ => format!("\\x{:02X}", b),
            })
            .collect()
    }

    /// Run until condition is met and return the rest of the instructions that follow the condition.
    pub fn run_until<F>(&mut self, instructions: &[Instr], mut here: F) -> Vec<Instr>
    where
        F: FnMut(&Instr) -> bool,
    {
        for (idx, instr) in instructions.iter().enumerate() {
            if here(instr) {
                return instructions[idx..].to_vec();
            }

            self.run_instruction(instr);
        }
        // We made it to the end of a completely pre-computable program!!!
        self.complete = true;
        vec![]
    }

    /// Run a single instruction.
    fn run_instruction(&mut self, instr: &Instr) {
        match instr {
            Instr::IncPtr(n) => {
                self.pointer = (self.pointer + *n as usize).min(self.tape.len() - 1);
            }
            Instr::DecPtr(n) => {
                self.pointer = self.pointer.saturating_sub(*n as usize);
            }
            Instr::Inc(n) => {
                self.tape[self.pointer] = self.tape[self.pointer].wrapping_add(*n as u8);
            }
            Instr::Dec(n) => {
                self.tape[self.pointer] = self.tape[self.pointer].wrapping_sub(*n as u8);
            }
            Instr::Output => {
                self.stdout
                    .get_or_insert_with(Vec::new)
                    .push((self.tape[self.pointer] as char).to_string());
            }
            Instr::Input => {
                use std::io::Read;
                let mut buffer = [0];
                let _ = std::io::stdin().read_exact(&mut buffer);
                self.tape[self.pointer] = buffer[0];
            }
            Instr::Jmp(loop_body) => {
                while self.tape[self.pointer] != 0 {
                    for instr in loop_body {
                        self.run_instruction(instr);
                    }
                }
            }
            Instr::Clear => {
                self.tape[self.pointer] = 0;
            }
            Instr::Copy(offset) => {
                let src_val = self.tape[self.pointer];
                let pos = (self.pointer as isize + offset).clamp(0, (self.tape.len() - 1) as isize)
                    as usize;
                self.tape[pos] = src_val;
            }
            Instr::ScanRight => {
                while self.pointer < self.tape.len() && self.tape[self.pointer] != 0 {
                    self.pointer += 1;
                }
                if self.pointer >= self.tape.len() {
                    self.pointer = self.tape.len() - 1;
                }
            }
            Instr::ScanLeft => {
                while self.pointer > 0 && self.tape[self.pointer] != 0 {
                    self.pointer -= 1;
                }
            }
            Instr::SetPtr(pos) => {
                self.pointer = *pos.clamp(&0, &((self.tape.len() - 1) as isize)) as usize;
            }
            Instr::Comment(_) => {}
        }
    }
}
