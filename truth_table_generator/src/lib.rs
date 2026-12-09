//! Truth Table Generator — CPTS 355 group project.
//!
//! | Module        | Owner  | Status in this branch                      |
//! |---------------|--------|--------------------------------------------|
//! | `parser`      | Aiden  | placeholder until Aiden's version lands    |
//! | `ast`         | Isaac  | placeholder (shared `Expr` type)           |
//! | `evaluator`   | Isaac  | placeholder                                |
//! | `table`       | Reed   | placeholder                                |
//! | `equivalence` | Reed   | placeholder                                |
//! | `transform`   | Cayden | rewrites + static/dynamic chaining         |
//! | `cli`         | Cayden | command-line front end                     |
//!
//! Integration tests for the whole pipeline live in `tests/`.

pub mod ast;
pub mod cli;
pub mod equivalence;
pub mod evaluator;
pub mod parser;
pub mod table;
pub mod transform;
