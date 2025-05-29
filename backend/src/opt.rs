/// Optimization passes.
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

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum OptLevel {
    /// All optimizations applied.
    Aggressive,
    /// Single pass optimizations.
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

impl Default for OptLevel {
    fn default() -> Self {
        Self::Basic
    }
}
