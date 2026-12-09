//! Evaluates a formula under one assignment of truth values.
//!
//! PLACEHOLDER — owned by Isaac (AST & Evaluator). Minimal version so the
//! table generator and Cayden's tests can run.

use crate::ast::Expr;
use std::collections::HashMap;

/// Maps each variable name to its truth value.
pub type Assignment = HashMap<String, bool>;

/// Evaluates `expr`. A variable missing from `env` counts as false.
pub fn eval(expr: &Expr, env: &Assignment) -> bool {
    match expr {
        Expr::Const(b) => *b,
        Expr::Var(v) => env.get(v).copied().unwrap_or(false),
        Expr::Not(a) => !eval(a, env),
        Expr::And(a, b) => eval(a, env) && eval(b, env),
        Expr::Or(a, b) => eval(a, env) || eval(b, env),
        Expr::Implies(a, b) => !eval(a, env) || eval(b, env),
    }
}
