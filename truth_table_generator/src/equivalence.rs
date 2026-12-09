//! Logical equivalence checking.
//!
//! PLACEHOLDER — owned by Reed (Table Generator & Equivalence Checker).
//! Cayden's tests call `equivalent` to confirm every rewrite keeps meaning.

use crate::ast::Expr;
use crate::evaluator::{Assignment, eval};
use crate::table::assignments;

/// The result of comparing two formulas.
#[derive(Debug, Clone, PartialEq)]
pub enum Equivalence {
    Equivalent,
    /// An assignment where the two formulas disagree.
    Differs(Assignment),
}

/// Compares two formulas over the union of their variables.
pub fn check(a: &Expr, b: &Expr) -> Equivalence {
    let mut vars = a.variables();
    for v in b.variables() {
        if !vars.contains(&v) {
            vars.push(v);
        }
    }
    vars.sort();
    for env in assignments(&vars) {
        if eval(a, &env) != eval(b, &env) {
            return Equivalence::Differs(env);
        }
    }
    Equivalence::Equivalent
}

/// True when the two formulas have identical truth tables.
pub fn equivalent(a: &Expr, b: &Expr) -> bool {
    check(a, b) == Equivalence::Equivalent
}
