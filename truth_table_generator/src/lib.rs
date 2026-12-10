//! Truth Table Generator — CPTS 355 group project.
//!
//! | Module        | Owner  | Status in this branch                      |
//! |---------------|--------|--------------------------------------------|
//! | `parser`      | Aiden  | Lexer and resursive descent parser         |
// | `ast`          | Reed   | Expression tree, traversal and printing    |
// | `evaluator`    | Reed   | Boolean expression evaluation              |
// | `table`        | Isaac  | Truth table generation and classification  |
// | `equivalence`  | Isaac  | Logical equivalence checking               |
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
