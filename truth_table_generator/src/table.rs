//! Truth table generation and classification.
//!
//! PLACEHOLDER — owned by Reed (Table Generator & Equivalence Checker).
//! Minimal version so the CLI's `table` command works.

use crate::ast::Expr;
use crate::evaluator::{Assignment, eval};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Classification {
    Tautology,
    Contradiction,
    Contingency,
}

impl fmt::Display for Classification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Classification::Tautology => "tautology",
            Classification::Contradiction => "contradiction",
            Classification::Contingency => "contingency",
        };
        write!(f, "{s}")
    }
}

/// Every assignment of `vars` (2^n of them), in counting order
/// starting from all-false.
pub fn assignments(vars: &[String]) -> Vec<Assignment> {
    let n = vars.len();
    (0..1u64 << n)
        .map(|bits| {
            vars.iter()
                .enumerate()
                .map(|(i, v)| (v.clone(), bits >> (n - 1 - i) & 1 == 1))
                .collect()
        })
        .collect()
}

pub struct TruthTable {
    pub vars: Vec<String>,
    /// One entry per assignment: the variable values (in `vars` order) and the result.
    pub rows: Vec<(Vec<bool>, bool)>,
}

impl TruthTable {
    pub fn new(expr: &Expr) -> TruthTable {
        let vars = expr.variables();
        let rows = assignments(&vars)
            .iter()
            .map(|env| (vars.iter().map(|v| env[v]).collect(), eval(expr, env)))
            .collect();
        TruthTable { vars, rows }
    }

    pub fn classify(&self) -> Classification {
        if self.rows.iter().all(|(_, r)| *r) {
            Classification::Tautology
        } else if self.rows.iter().all(|(_, r)| !*r) {
            Classification::Contradiction
        } else {
            Classification::Contingency
        }
    }

    /// Renders the table with `header` as the result column's title.
    pub fn render(&self, header: &str) -> String {
        let b = |x: bool| if x { "T" } else { "F" };
        let mut cols: Vec<&str> = self.vars.iter().map(String::as_str).collect();
        cols.push(header);
        let widths: Vec<usize> = cols.iter().map(|c| c.len()).collect();

        let mut out = String::new();
        out.push_str(&cols.join(" | "));
        out.push('\n');
        out.push_str(
            &widths
                .iter()
                .map(|w| "-".repeat(*w))
                .collect::<Vec<_>>()
                .join("-+-"),
        );
        out.push('\n');
        for (vals, result) in &self.rows {
            let cells: Vec<String> = vals
                .iter()
                .chain(std::iter::once(result))
                .zip(&widths)
                .map(|(v, w)| format!("{:<w$}", b(*v), w = *w))
                .collect();
            out.push_str(cells.join(" | ").trim_end());
            out.push('\n');
        }
        out
    }
}
