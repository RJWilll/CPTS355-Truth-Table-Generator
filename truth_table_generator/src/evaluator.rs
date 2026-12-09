use crate::ast::{Ast, Expr};
use std::collections::HashMap;
use std::fmt;

pub type Assignment = HashMap<String, bool>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnboundVariable(pub String);

impl fmt::Display for UnboundVariable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "variable '{}' has no value", self.0)
    }
}

impl std::error::Error for UnboundVariable {}

pub trait Evaluate: Ast {
    fn eval(&self, env: &Assignment) -> bool;

    fn try_eval(&self, env: &Assignment) -> Result<bool, UnboundVariable>;
}

impl Evaluate for Expr {
    fn eval(&self, env: &Assignment) -> bool {
        match self {
            Expr::Const(b) => *b,
            Expr::Var(v) => env.get(v).copied().unwrap_or(false),
            Expr::Not(a) => !a.eval(env),
            Expr::And(a, b) => a.eval(env) && b.eval(env),
            Expr::Or(a, b) => a.eval(env) || b.eval(env),
            Expr::Implies(a, b) => !a.eval(env) || b.eval(env),
        }
    }

    fn try_eval(&self, env: &Assignment) -> Result<bool, UnboundVariable> {
        Ok(match self {
            Expr::Const(b) => *b,
            Expr::Var(v) => *env.get(v).ok_or_else(|| UnboundVariable(v.clone()))?,
            Expr::Not(a) => !a.try_eval(env)?,
            Expr::And(a, b) => a.try_eval(env)? && b.try_eval(env)?,
            Expr::Or(a, b) => a.try_eval(env)? || b.try_eval(env)?,
            Expr::Implies(a, b) => !a.try_eval(env)? || b.try_eval(env)?,
        })
    }
}

pub fn eval(expr: &Expr, env: &Assignment) -> bool {
    expr.eval(env)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, bool)]) -> Assignment {
        pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    fn v(n: &str) -> Expr {
        Expr::var(n)
    }

    #[test]
    fn constants_and_variables() {
        assert!(eval(&Expr::Const(true), &env(&[])));
        assert!(!eval(&Expr::Const(false), &env(&[])));
        assert!(eval(&v("p"), &env(&[("p", true)])));
        assert!(!eval(&v("p"), &env(&[("p", false)])));
    }

    #[test]
    fn missing_variable_counts_as_false() {
        assert!(!eval(&v("p"), &env(&[])));
        assert!(eval(&Expr::not(v("p")), &env(&[])));
    }

    #[test]
    fn not_truth_table() {
        let e = Expr::not(v("p"));
        assert!(eval(&e, &env(&[("p", false)])));
        assert!(!eval(&e, &env(&[("p", true)])));
    }

    fn check_binary(make: fn(Expr, Expr) -> Expr, expected: [bool; 4]) {
        let e = make(v("p"), v("q"));
        let rows = [(false, false), (false, true), (true, false), (true, true)];
        for ((p, q), want) in rows.into_iter().zip(expected) {
            assert_eq!(eval(&e, &env(&[("p", p), ("q", q)])), want, "p={p} q={q}");
        }
    }

    #[test]
    fn and_truth_table() {
        check_binary(Expr::and, [false, false, false, true]);
    }

    #[test]
    fn or_truth_table() {
        check_binary(Expr::or, [false, true, true, true]);
    }

    #[test]
    fn implies_truth_table() {
        check_binary(Expr::implies, [true, true, false, true]);
    }

    #[test]
    fn nested_formula() {
        let xor = Expr::and(
            Expr::or(v("p"), v("q")),
            Expr::not(Expr::and(v("p"), v("q"))),
        );
        assert!(!eval(&xor, &env(&[("p", true), ("q", true)])));
        assert!(eval(&xor, &env(&[("p", true), ("q", false)])));
        assert!(!eval(&xor, &env(&[("p", false), ("q", false)])));
    }

    #[test]
    fn de_morgan_holds_on_every_row() {
        let lhs = Expr::not(Expr::and(v("p"), v("q")));
        let rhs = Expr::or(Expr::not(v("p")), Expr::not(v("q")));
        for p in [false, true] {
            for q in [false, true] {
                let e = env(&[("p", p), ("q", q)]);
                assert_eq!(eval(&lhs, &e), eval(&rhs, &e));
            }
        }
    }

    #[test]
    fn trait_method_and_free_function_agree() {
        let e = Expr::implies(v("p"), Expr::or(v("q"), Expr::Const(false)));
        let a = env(&[("p", true), ("q", false)]);
        assert_eq!(e.eval(&a), eval(&e, &a));
    }

    #[test]
    fn try_eval_reports_unbound_variable() {
        let e = Expr::and(v("p"), v("q"));
        assert_eq!(
            e.try_eval(&env(&[("p", true)])),
            Err(UnboundVariable("q".into()))
        );
        assert_eq!(e.try_eval(&env(&[("p", true), ("q", true)])), Ok(true));
    }

    #[test]
    fn try_eval_skips_unused_branches_like_eval() {
        let e = Expr::and(v("p"), v("missing"));
        assert_eq!(e.try_eval(&env(&[("p", false)])), Ok(false));
    }

    #[test]
    fn deep_tree_does_not_overflow() {
        let mut e = Expr::Const(true);
        for _ in 0..2000 {
            e = Expr::not(e);
        }
        assert!(eval(&e, &env(&[])));
    }
}