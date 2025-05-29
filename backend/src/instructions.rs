use std::ops::AddAssign;

/// Brainfuck instructions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instr {
    /// `>`
    IncPtr(isize),
    /// `<`
    DecPtr(isize),
    /// `+`
    Inc(isize),
    /// `-`
    Dec(isize),
    /// `.`
    Output,
    /// `,`
    Input,
    /// `[]`
    Jmp(Vec<Instr>),

    // Specialized optimization instructions
    /// `[+]`/`[-]`
    Clear,
    /// Copy instruction.
    Copy(isize),
    /// `[>]`
    ScanRight,
    /// `[<]`
    ScanLeft,
    /// Internal opcode.
    SetPtr(isize),
    /// Set a comment.
    Comment(String),
}

impl Instr {
    /// Does instruction have pure code (no observable side-effects)?
    pub fn has_pure(&self) -> bool {
        match self {
            Self::Jmp(jmp) => jmp.iter().all(Instr::has_pure),
            Self::Input | Self::Output => false,
            _ => true,
        }
    }

    /// Does instruction have pure code (nothing that affects code running)?
    pub fn has_pure_with_output(&self) -> bool {
        match self {
            Self::Jmp(jmp) => jmp.iter().all(Instr::has_pure_with_output),
            Self::Input => false,
            _ => true,
        }
    }
}

impl AddAssign for Instr {
    fn add_assign(&mut self, rhs: Self) {
        match (&self, rhs) {
            (Self::IncPtr(lhs), Self::IncPtr(rhs)) => *self = Self::IncPtr(*lhs + rhs),
            // IncPtr(1) + DecPtr(2) = DecPtr(1)
            (Self::IncPtr(lhs), Self::DecPtr(rhs)) => {
                let out = lhs + -rhs;
                *self = if out < 0 {
                    Self::DecPtr(out.abs())
                } else {
                    Self::IncPtr(out)
                }
            }
            (Self::DecPtr(lhs), Self::DecPtr(rhs)) => *self = Self::DecPtr(*lhs + rhs),

            // DecPtr(1) + IncPtr(2) = IncPtr(1)
            (Self::DecPtr(lhs), Self::IncPtr(rhs)) => {
                let out = -lhs + rhs;
                *self = if out > 0 {
                    Self::IncPtr(out)
                } else {
                    Self::DecPtr(out.abs())
                }
            }
            (Self::Inc(lhs), Self::Inc(rhs)) => *self = Self::Inc(*lhs + rhs),
            (Self::Inc(lhs), Self::Dec(rhs)) => {
                let out = lhs + -rhs;
                *self = if out < 0 {
                    Self::Dec(out.abs())
                } else {
                    Self::Inc(out)
                }
            }
            (Self::Dec(lhs), Self::Dec(rhs)) => *self = Self::Dec(*lhs + rhs),
            (Self::Dec(lhs), Self::Inc(rhs)) => {
                let out = -lhs + rhs;
                *self = if out > 0 {
                    Self::Inc(out)
                } else {
                    Self::Dec(out.abs())
                }
            }
            _ => {}
        }
    }
}
