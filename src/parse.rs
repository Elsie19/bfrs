use std::{collections::VecDeque, str::FromStr};

use pest_consume::Parser;

use pest_consume::match_nodes;

#[derive(Parser, Debug)]
#[grammar = "instructions.pest"]
pub struct Ir {
    ir: VecDeque<Instr>,
}

#[derive(Debug, Clone)]
pub enum Instr {
    /// `>`
    IncPtr(usize),
    /// `<`
    DecPtr(usize),
    /// `+`
    Inc(usize),
    /// `-`
    Dec(usize),
    /// `.`
    Output,
    /// `,`
    Input,
    /// `[]`
    Jmp(Vec<Instr>),
}

#[derive(Debug, Ord, PartialOrd, PartialEq, Eq)]
pub enum OptLevel {
    Aggressive,
    Peephole,
    Basic,
}

pub trait OptimizationPasses {
    fn strip_beginning_bracket_comments(&mut self);

    fn optimize(&mut self, opt_level: OptLevel) {
        todo!();
    }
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
        }
    }
}

impl IntoIterator for Ir {
    type Item = Instr;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        Vec::from(self.ir).into_iter()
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
            [instructions(instrs).., EOI(_)] => instrs.collect(),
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
        if let Some(Instr::Jmp(_)) = self.ir.front() {
            self.ir.pop_front();
        }
    }
}
