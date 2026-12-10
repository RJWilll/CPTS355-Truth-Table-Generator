//! Logical equivalence checking.
//!
//! Owned by Isaac (Table Generator & Equivalence Checker).
//!
//! Compares two logical formulas by evaluating both under every
//! possible assignment of their combined variables. Returns whether
//! they are equivalent or provides a counterexample assignment.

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



#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    fn formula(input: &str) -> Expr {
        parse(input).unwrap()
    }

    /// Checks that logically equivalent formulas are identified correctly.
    #[test]
    fn identifies_equivalent_formulas() {
        let a = formula("!(p & q)");
        let b = formula("!p | !q");

        assert_eq!(check(&a, &b), Equivalence::Equivalent);
        assert!(equivalent(&a, &b));
    }

    /// Checks that formulas with different truth tables are identified.
    #[test]
    fn identifies_non_equivalent_formulas() {
        let a = formula("p -> q");
        let b = formula("q -> p");

        assert!(!equivalent(&a, &b));

        assert!(matches!(
            check(&a, &b),
            Equivalence::Differs(_)
        ));
    }

    /// Checks that the counterexample contains the variables
    /// needed to evaluate both formulas.
    #[test]
    fn counterexample_contains_all_variables() {
        let a = formula("p");
        let b = formula("q");

        match check(&a, &b) {
            Equivalence::Differs(env) => {
                assert!(env.contains_key("p"));
                assert!(env.contains_key("q"));
                assert_ne!(eval(&a, &env), eval(&b, &env));
            }
            Equivalence::Equivalent => {
                panic!("Expected a counterexample");
            }
        }
    }

    /// Checks formulas that use different variables but are equivalent.
    #[test]
    fn handles_different_variable_sets() {
        let a = formula("p | (q & !q)");
        let b = formula("p");

        assert!(equivalent(&a, &b));
    }

    /// Checks that identical formulas are always equivalent.
    #[test]
    fn identical_formulas_are_equivalent() {
        let a = formula("p & q");

        assert!(equivalent(&a, &a));
    }

    /// Checks equivalence between formulas containing constants.
    #[test]
    fn handles_constants() {
        let a = formula("T");
        let b = formula("p | !p");

        assert!(equivalent(&a, &b));
    }
}