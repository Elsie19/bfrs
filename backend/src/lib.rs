//! Backend library for anything relating to brainfuck.

/// Brainfuck instructions.
pub mod instructions;
/// Intermediate Representation for Brainfuck.
pub mod ir;
/// Internal Brainfuck machine to precompute output and state.
pub mod machine;
/// Optimization passes.
pub mod opt;
/// Build targets
pub mod targets;
