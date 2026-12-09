//! Shared formula type.
//!
//! PLACEHOLDER — owned by Isaac (AST & Evaluator). This is the temporary copy
//! Cayden works against until Isaac's version lands. When swapping it out,
//! keep the variant names (or update `transform.rs` to match).

use std::fmt;

/// A propositional logic formula, stored as a tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Const(bool),
    Var(String),
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Implies(Box<Expr>, Box<Expr>),
}

// Small constructors so building trees by hand (tests, rewrites) stays readable.
impl Expr {
    pub fn var(name: &str) -> Expr {
        Expr::Var(name.to_string())
    }
    #[allow(clippy::should_implement_trait)] // a constructor, not the `!` operator
    pub fn not(e: Expr) -> Expr {
        Expr::Not(Box::new(e))
    }
    pub fn and(a: Expr, b: Expr) -> Expr {
        Expr::And(Box::new(a), Box::new(b))
    }
    pub fn or(a: Expr, b: Expr) -> Expr {
        Expr::Or(Box::new(a), Box::new(b))
    }
    pub fn implies(a: Expr, b: Expr) -> Expr {
        Expr::Implies(Box::new(a), Box::new(b))
    }

    /// Binding strength used by `Display` to decide where parentheses go.
    /// Higher binds tighter. Matches the parser: ! > & > | > ->
    fn precedence(&self) -> u8 {
        match self {
            Expr::Const(_) | Expr::Var(_) | Expr::Not(_) => 4,
            Expr::And(..) => 3,
            Expr::Or(..) => 2,
            Expr::Implies(..) => 1,
        }
    }

    /// Distinct variable names in the formula, sorted alphabetically.
    pub fn variables(&self) -> Vec<String> {
        fn walk(e: &Expr, out: &mut Vec<String>) {
            match e {
                Expr::Const(_) => {}
                Expr::Var(v) => {
                    if !out.contains(v) {
                        out.push(v.clone());
                    }
                }
                Expr::Not(a) => walk(a, out),
                Expr::And(a, b) | Expr::Or(a, b) | Expr::Implies(a, b) => {
                    walk(a, out);
                    walk(b, out);
                }
            }
        }
        let mut out = Vec::new();
        walk(self, &mut out);
        out.sort();
        out
    }
}

/// Prints formulas in the same syntax the parser reads, with only the
/// parentheses needed so the output can be parsed back to the same tree.
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Write a child, adding parens when it binds looser than `min`.
        let child = |f: &mut fmt::Formatter<'_>, e: &Expr, min: u8| {
            if e.precedence() < min {
                write!(f, "({e})")
            } else {
                write!(f, "{e}")
            }
        };
        match self {
            Expr::Const(true) => write!(f, "T"),
            Expr::Const(false) => write!(f, "F"),
            Expr::Var(v) => write!(f, "{v}"),
            Expr::Not(a) => {
                write!(f, "!")?;
                child(f, a, 4)
            }
            // & and | are associative, so a same-precedence left child needs
            // no parens; a same-precedence right child gets them so the
            // printed form re-parses to the identical tree.
            Expr::And(a, b) => {
                child(f, a, 3)?;
                write!(f, " & ")?;
                child(f, b, 4)
            }
            Expr::Or(a, b) => {
                child(f, a, 2)?;
                write!(f, " | ")?;
                child(f, b, 3)
            }
            // -> is right-associative: a -> b -> c means a -> (b -> c).
            Expr::Implies(a, b) => {
                child(f, a, 2)?;
                write!(f, " -> ")?;
                child(f, b, 1)
            }
        }
    }
}
