use clap::ValueEnum;
use std::collections::HashMap;
use std::fmt::Debug;
use std::ops::AddAssign;
use std::str::FromStr;

use pest_consume::Parser;

use pest_consume::match_nodes;

use crate::machine::Machine;

#[derive(Parser)]
#[grammar = "instructions.pest"]
pub struct Ir {
    ir: Vec<Instr>,
    /// Maximum tape size.
    pub tape_size: usize,
    /// Precomputed tape.
    pub prelude: Vec<u8>,
    /// Pointer.
    pub pointer: isize,
    pub machine: Machine,
}

impl Default for Ir {
    fn default() -> Self {
        Self {
            ir: vec![],
            tape_size: 30_000,
            prelude: vec![],
            pointer: 0,
            machine: Machine::new(30_000),
        }
    }
}

impl Debug for Ir {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(&self.ir).finish()
    }
}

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
    SetPtr(isize),
    Comment(String),
}

impl Instr {
    pub fn has_pure(&self) -> bool {
        match self {
            Self::Jmp(jmp) => jmp.iter().all(Instr::has_pure),
            Self::Input | Self::Output => false,
            _ => true,
        }
    }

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

#[derive(Debug, PartialEq, Eq, Clone, Copy, ValueEnum)]
pub enum OptLevel {
    Aggressive,
    Peephole,
    /// Basic optimizations, such as removing beginning loop comments.
    Basic,
}

impl PartialOrd for OptLevel {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for OptLevel {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use OptLevel::*;
        match (self, other) {
            (Basic, Basic) => std::cmp::Ordering::Equal,
            (Basic, _) => std::cmp::Ordering::Less,
            (Peephole, Basic) => std::cmp::Ordering::Greater,
            (Peephole, Peephole) => std::cmp::Ordering::Equal,
            (Peephole, Aggressive) => std::cmp::Ordering::Less,
            (Aggressive, Aggressive) => std::cmp::Ordering::Equal,
            (Aggressive, _) => std::cmp::Ordering::Greater,
        }
    }
}

/// Optimization passes for [`Vec<Instr>`].
pub trait OptimizationPasses {
    /// Loops that are the very first instruction in a brainfuck program are useless, and usually
    /// used for comments, so we can strip those.
    fn strip_beginning_bracket_comments(&mut self);

    /// Compress multiple single instructions into one.
    fn contraction(&mut self);

    /// In brainfuck, a common idiom is `[-]`/`[+]` to reset the current element, but this takes at
    /// most 255 iterations, which can be easily compressed into just one, which is to do `set mem[p] = 0`.
    fn clear_loops(&mut self);

    /// Loop backwards over the code, and remove any code until a side-effect is reached.
    fn clear_dead_sideeffects(&mut self);

    /// Flatten copy loops into constant time operations.
    fn flatten_copy_loops(&mut self);

    /// Precompute as much as possible before hitting an input side-effect (output side-effects are
    /// ok).
    fn precompute(&mut self);

    fn optimize(&mut self, opt_level: OptLevel);
}

impl Default for OptLevel {
    fn default() -> Self {
        Self::Basic
    }
}

impl FromIterator<Instr> for Ir {
    fn from_iter<T: IntoIterator<Item = Instr>>(iter: T) -> Self {
        Self {
            ir: iter.into_iter().collect(),
            ..Default::default()
        }
    }
}

impl IntoIterator for Ir {
    type Item = Instr;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.ir.into_iter()
    }
}

type Node<'i> = pest_consume::Node<'i, Rule, ()>;

#[pest_consume::parser]
impl Ir {
    fn EOI(_input: Node) -> Result<(), pest_consume::Error<Rule>> {
        Ok(())
    }

    fn inc_ptr(_input: Node) -> Result<Instr, pest_consume::Error<Rule>> {
        Ok(Instr::IncPtr(1))
    }

    fn dec_ptr(_input: Node) -> Result<Instr, pest_consume::Error<Rule>> {
        Ok(Instr::DecPtr(1))
    }

    fn inc(_input: Node) -> Result<Instr, pest_consume::Error<Rule>> {
        Ok(Instr::Inc(1))
    }

    fn dec(_input: Node) -> Result<Instr, pest_consume::Error<Rule>> {
        Ok(Instr::Dec(1))
    }

    fn output(_input: Node) -> Result<Instr, pest_consume::Error<Rule>> {
        Ok(Instr::Output)
    }

    fn input(_input: Node) -> Result<Instr, pest_consume::Error<Rule>> {
        Ok(Instr::Input)
    }

    fn jmp(input: Node) -> Result<Instr, pest_consume::Error<Rule>> {
        Ok(Instr::Jmp(match_nodes!(input.into_children();
            [instructions(instrs)..] => instrs.collect(),
        )))
    }

    fn instructions(input: Node) -> Result<Instr, pest_consume::Error<Rule>> {
        Ok(match_nodes!(input.into_children();
            [inc_ptr(ptr)] => ptr,
            [dec_ptr(ptr)] => ptr,
            [inc(ptr)] => ptr,
            [dec(ptr)] => ptr,
            [output(ptr)] => ptr,
            [input(ptr)] => ptr,
            [jmp(ptr)] => ptr,
        ))
    }

    fn program(input: Node) -> Result<Self, pest_consume::Error<Rule>> {
        Ok(match_nodes!(input.into_children();
            [instructions(instrs).., EOI(())] => instrs.collect(),
        ))
    }
}

impl FromStr for Ir {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inputs = Self::parse(Rule::program, s)?;

        let input = inputs.single()?;

        Ok(Self::program(input)?)
    }
}

impl OptimizationPasses for Ir {
    fn strip_beginning_bracket_comments(&mut self) {
        if let Some(Instr::Jmp(_)) = self.ir.first() {
            self.ir.remove(0);
        }
    }

    fn contraction(&mut self) {
        let mut new_ir = Vec::with_capacity(self.ir.len());
        let mut iter = self.ir.drain(..).peekable();

        while let Some(mut cur_instr) = iter.next() {
            if let Instr::Jmp(ref mut inner) = cur_instr {
                let mut sub_ir = Ir {
                    ir: std::mem::take(inner),
                    tape_size: self.tape_size,
                    prelude: self.prelude.clone(),
                    pointer: self.pointer,
                    machine: self.machine.clone(),
                };
                sub_ir.contraction();
                *inner = sub_ir.ir;
            }

            while let Some(next_instr) = iter.peek() {
                let mut temp = cur_instr.clone();
                let mut next_instr = next_instr.clone();

                if let Instr::Jmp(ref mut inner) = next_instr {
                    let mut sub_ir = Ir {
                        ir: std::mem::take(inner),
                        tape_size: self.tape_size,
                        prelude: self.prelude.clone(),
                        pointer: self.pointer,
                        machine: self.machine.clone(),
                    };
                    sub_ir.contraction();
                    *inner = sub_ir.ir;
                }

                temp += next_instr;

                if temp == cur_instr {
                    break;
                } else {
                    cur_instr = temp;
                    iter.next(); // Swallow the `next_instr` instruction.
                }
            }

            new_ir.push(cur_instr);
        }

        drop(iter);
        self.ir = new_ir;
    }

    fn flatten_copy_loops(&mut self) {
        flatten(&mut self.ir);

        fn flatten(ir: &mut Vec<Instr>) {
            let mut i = 0;
            while i < ir.len() {
                match &mut ir[i] {
                    Instr::Jmp(body) => {
                        flatten(body);

                        if let Some(copies) = found_copy_loop(body) {
                            ir.remove(i);

                            for (offset, count) in &copies {
                                for _ in 0..*count {
                                    ir.insert(i, Instr::Copy(*offset));
                                    i += 1;
                                }
                            }

                            ir.insert(i, Instr::Clear);
                        } else {
                            i += 1;
                        }
                    }
                    _ => i += 1,
                }
            }
        }

        fn found_copy_loop(body: &[Instr]) -> Option<Vec<(isize, isize)>> {
            let mut offset = 0;
            let mut copies: HashMap<isize, isize> = HashMap::new();
            let mut found_sub_at_zero = false;

            for instr in body {
                match instr {
                    Instr::IncPtr(n) => offset += *n,
                    Instr::DecPtr(n) => offset -= *n,
                    Instr::Inc(n) => {
                        if offset == 0 {
                            if *n != 0 {
                                return None;
                            }
                        } else {
                            if *n <= 0 {
                                return None;
                            }
                            *copies.entry(offset).or_insert(0) += *n;
                        }
                    }
                    Instr::Dec(n) => {
                        if offset == 0 {
                            // Must be exactly one subtraction of 1 at zero offset
                            if *n != 1 || found_sub_at_zero {
                                return None;
                            }
                            found_sub_at_zero = true;
                        } else {
                            // No decrements allowed outside zero offset
                            return None;
                        }
                    }
                    // Any other instruction invalidates the pattern
                    _ => return None,
                }
            }

            if offset != 0 {
                return None;
            }

            if !found_sub_at_zero || copies.is_empty() {
                return None;
            }

            let mut res: Vec<(isize, isize)> = copies.into_iter().collect();
            res.sort_by_key(|(off, _)| *off);

            Some(res)
        }
    }

    fn clear_dead_sideeffects(&mut self) {
        while let Some(instr) = self.ir.pop() {
            match instr {
                Instr::Input | Instr::Output => {
                    // We hit some form of side-effect, so put it back.
                    self.ir.push(instr);
                    break;
                }
                jmp @ Instr::Jmp(_) if !jmp.has_pure() => {
                    self.ir.push(jmp);
                    break;
                }
                // Remove it, it has no effect on the final code.
                _ => {}
            }
        }

        // For read clobbering, we remove reads where the value gets overwritten without
        // side-effects happening to it.
        let mut pointer = 0;
        let mut cell_state: HashMap<isize, bool> = HashMap::new();

        let mut new_ir = Vec::with_capacity(self.ir.len());

        for instr in self.ir.drain(..) {
            let mut skip = false;
            match &instr {
                Instr::IncPtr(n) => pointer += *n,
                Instr::DecPtr(n) => pointer -= *n,
                Instr::SetPtr(n) => pointer = *n,
                Instr::Inc(_) | Instr::Dec(_) => {
                    cell_state.insert(pointer, true);
                }
                Instr::Output | Instr::Clear | Instr::Jmp(_) => {
                    cell_state.insert(pointer, false);
                }
                Instr::Input => {
                    if cell_state.get(&pointer) == Some(&true) {
                        skip = true;
                    }

                    cell_state.insert(pointer, false);
                }
                Instr::Copy(_) | Instr::ScanLeft | Instr::ScanRight | Instr::Comment(_) => {}
            }

            if !skip {
                new_ir.push(instr);
            }
        }

        self.ir = new_ir;
    }

    fn precompute(&mut self) {
        let mut machine = Machine::new(self.tape_size);
        let after = machine.run_until(&self.ir, |instr| !Instr::has_pure_with_output(instr));

        // Preseed shit.
        self.prelude = machine.tape.to_vec();
        self.pointer = machine.pointer as isize;
        self.machine = machine;
        self.ir = after;
    }

    fn clear_loops(&mut self) {
        clear_instrs(&mut self.ir);

        fn clear_instrs(ir: &mut [Instr]) {
            for instr in ir.iter_mut() {
                if let Instr::Jmp(jmp) = instr {
                    clear_instrs(jmp);

                    match jmp.as_slice() {
                        [Instr::Inc(1)] | [Instr::Dec(1)] => *instr = Instr::Clear,
                        [Instr::IncPtr(1)] => *instr = Instr::ScanRight,
                        [Instr::DecPtr(1)] => *instr = Instr::ScanLeft,
                        _ => {}
                    }
                }
            }
        }
    }

    fn optimize(&mut self, opt_level: OptLevel) {
        if opt_level >= OptLevel::Basic {
            print!("[>]: Stripping comments [{}->", self.length());
            self.strip_beginning_bracket_comments();
            println!("{}]", self.length());
        }
        if opt_level >= OptLevel::Peephole {
            print!(
                "[>]: Replacing zeroing loops with constants [{}->",
                self.length()
            );
            self.clear_loops();
            println!("{}]", self.length());

            print!("[>]: Contracting alike operations [{}->", self.length());
            self.contraction();
            println!("{}]", self.length());
        }
        if opt_level >= OptLevel::Aggressive {
            // self.flatten_copy_loops();

            print!(
                "[>]: Clearing dead code and side effects [{}->",
                self.length()
            );
            self.clear_dead_sideeffects();
            println!("{}]", self.length());

            print!("[>]: Precomputing operations [{}->", self.length());
            self.precompute();
            println!("{}]", self.length());
        }
    }
}

impl Ir {
    /// Get length of instructions.
    pub fn length(&self) -> usize {
        fn count(instrs: &[Instr]) -> usize {
            instrs
                .iter()
                .map(|instr| match instr {
                    Instr::Jmp(nested) => 1 + count(nested),
                    _ => 1,
                })
                .sum()
        }

        count(&self.ir)
    }
}
