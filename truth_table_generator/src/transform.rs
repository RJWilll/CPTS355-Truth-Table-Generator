//! Rewrites that turn a formula into an equivalent one.
//!
//! Owned by Cayden (Transformer, CLI, and Integration Tests).
//!
//! Three rewrites, each a recursive pattern match over `Expr`:
//!   * `RemoveOr`       a | b   =>  !(!a & !b)            (De Morgan)
//!   * `RemoveImplies`  a -> b  =>  !a | b                (material implication)
//!   * `PushNegation`   moves every ! down until it sits on a variable, using
//!     De Morgan's laws and !!a => a (negation normal form)
//!
//! Ownership: every rewrite *borrows* its input (`&Expr`) and builds a brand
//! new tree. The original is never changed, so callers can print the before
//! and after forms side by side and check them for equivalence.
//!
//! Chaining: rewrites share the `Rewrite` trait and can be chained two ways.
//!   * Static dispatch — `RemoveImplies.then(PushNegation)` builds a
//!     `Chain<RemoveImplies, PushNegation>`. The compiler knows every step's
//!     concrete type, so it generates a specialised `apply` with direct calls
//!     (monomorphisation). The chain must be known at compile time.
//!   * Dynamic dispatch — `Pipeline` holds `Vec<Box<dyn Rewrite>>`. Each call
//!     to `apply` goes through a vtable, but the steps can be picked at run
//!     time, which is what the CLI needs (`rewrite no-implies,nnf ...`).
//!
//! Both give the same result; the tests check that they agree.

use crate::ast::Expr;

/// One rewrite step. Implementations must return a formula logically
/// equivalent to their input.
pub trait Rewrite {
    /// Short name used on the command line, e.g. "no-or".
    fn name(&self) -> &'static str;

    /// Builds the rewritten formula, leaving `expr` untouched.
    fn apply(&self, expr: &Expr) -> Expr;

    /// Runs `self` and then `next`, chained with static dispatch.
    fn then<R: Rewrite>(self, next: R) -> Chain<Self, R>
    where
        Self: Sized,
    {
        Chain {
            first: self,
            second: next,
        }
    }
}

// ---------------------------------------------------------------------------
// The three rewrites
// ---------------------------------------------------------------------------

/// Replaces every `a | b` with `!(!a & !b)`.
pub struct RemoveOr;

impl Rewrite for RemoveOr {
    fn name(&self) -> &'static str {
        "no-or"
    }

    fn apply(&self, expr: &Expr) -> Expr {
        match expr {
            Expr::Const(_) | Expr::Var(_) => expr.clone(),
            Expr::Not(a) => Expr::not(self.apply(a)),
            Expr::And(a, b) => Expr::and(self.apply(a), self.apply(b)),
            Expr::Or(a, b) => Expr::not(Expr::and(
                Expr::not(self.apply(a)),
                Expr::not(self.apply(b)),
            )),
            Expr::Implies(a, b) => Expr::implies(self.apply(a), self.apply(b)),
        }
    }
}

/// Replaces every `a -> b` with `!a | b`.
pub struct RemoveImplies;

impl Rewrite for RemoveImplies {
    fn name(&self) -> &'static str {
        "no-implies"
    }

    fn apply(&self, expr: &Expr) -> Expr {
        match expr {
            Expr::Const(_) | Expr::Var(_) => expr.clone(),
            Expr::Not(a) => Expr::not(self.apply(a)),
            Expr::And(a, b) => Expr::and(self.apply(a), self.apply(b)),
            Expr::Or(a, b) => Expr::or(self.apply(a), self.apply(b)),
            Expr::Implies(a, b) => Expr::or(Expr::not(self.apply(a)), self.apply(b)),
        }
    }
}

/// Pushes negations inward until each `!` applies directly to a variable
/// (negation normal form). Negated constants are folded: `!T` => `F`.
///
/// Any `->` left in the formula is kept, but a negated one is rewritten,
/// since `!(a -> b)` is equivalent to `a & !b`.
pub struct PushNegation;

impl PushNegation {
    /// Negation normal form of `!expr`, built without ever wrapping a
    /// compound formula in `!`.
    fn negate(&self, expr: &Expr) -> Expr {
        match expr {
            Expr::Const(b) => Expr::Const(!b),
            Expr::Var(_) => Expr::not(expr.clone()),
            // !!a => a
            Expr::Not(a) => self.apply(a),
            // !(a & b) => !a | !b
            Expr::And(a, b) => Expr::or(self.negate(a), self.negate(b)),
            // !(a | b) => !a & !b
            Expr::Or(a, b) => Expr::and(self.negate(a), self.negate(b)),
            // !(a -> b) => a & !b
            Expr::Implies(a, b) => Expr::and(self.apply(a), self.negate(b)),
        }
    }
}

impl Rewrite for PushNegation {
    fn name(&self) -> &'static str {
        "nnf"
    }

    fn apply(&self, expr: &Expr) -> Expr {
        match expr {
            Expr::Const(_) | Expr::Var(_) => expr.clone(),
            Expr::Not(a) => self.negate(a),
            Expr::And(a, b) => Expr::and(self.apply(a), self.apply(b)),
            Expr::Or(a, b) => Expr::or(self.apply(a), self.apply(b)),
            Expr::Implies(a, b) => Expr::implies(self.apply(a), self.apply(b)),
        }
    }
}

// ---------------------------------------------------------------------------
// Chaining: static dispatch
// ---------------------------------------------------------------------------

/// Two rewrites run one after the other, resolved at compile time.
/// Built with `Rewrite::then`; chains nest, e.g. `a.then(b).then(c)`.
pub struct Chain<A, B> {
    first: A,
    second: B,
}

impl<A: Rewrite, B: Rewrite> Rewrite for Chain<A, B> {
    fn name(&self) -> &'static str {
        "chain"
    }

    fn apply(&self, expr: &Expr) -> Expr {
        self.second.apply(&self.first.apply(expr))
    }
}

/// Applies any rewrite through a generic parameter, so the call is
/// monomorphised (static dispatch). Compare with `Pipeline::apply`.
pub fn apply_static<R: Rewrite>(rewrite: &R, expr: &Expr) -> Expr {
    rewrite.apply(expr)
}

// ---------------------------------------------------------------------------
// Chaining: dynamic dispatch
// ---------------------------------------------------------------------------

/// Every step name the CLI accepts, in the order they are documented.
pub const STEP_NAMES: [&str; 3] = ["no-or", "no-implies", "nnf"];

/// Looks up a rewrite by its command-line name.
pub fn step_by_name(name: &str) -> Option<Box<dyn Rewrite>> {
    match name {
        "no-or" => Some(Box::new(RemoveOr)),
        "no-implies" => Some(Box::new(RemoveImplies)),
        "nnf" => Some(Box::new(PushNegation)),
        _ => None,
    }
}

/// A list of rewrites chosen at run time, applied in order through
/// trait objects (dynamic dispatch).
#[derive(Default)]
pub struct Pipeline {
    steps: Vec<Box<dyn Rewrite>>,
}

impl Pipeline {
    pub fn new() -> Pipeline {
        Pipeline::default()
    }

    /// Adds a step to the end of the pipeline.
    pub fn push(&mut self, step: Box<dyn Rewrite>) {
        self.steps.push(step);
    }

    /// Builds a pipeline from comma-separated step names, e.g. "no-implies,nnf".
    pub fn from_names(spec: &str) -> Result<Pipeline, String> {
        let mut pipeline = Pipeline::new();
        for name in spec.split(',').map(str::trim) {
            let step = step_by_name(name).ok_or_else(|| {
                format!(
                    "unknown rewrite '{name}' (choose from: {})",
                    STEP_NAMES.join(", ")
                )
            })?;
            pipeline.push(step);
        }
        Ok(pipeline)
    }

    pub fn names(&self) -> Vec<&'static str> {
        self.steps.iter().map(|s| s.name()).collect()
    }

    /// Runs every step in order. Returns the final formula together with the
    /// formula after each step, so the CLI can show the work.
    pub fn apply_with_steps(&self, expr: &Expr) -> (Expr, Vec<(&'static str, Expr)>) {
        let mut current = expr.clone();
        let mut history = Vec::with_capacity(self.steps.len());
        for step in &self.steps {
            current = step.apply(&current);
            history.push((step.name(), current.clone()));
        }
        (current, history)
    }

    pub fn apply(&self, expr: &Expr) -> Expr {
        self.steps
            .iter()
            .fold(expr.clone(), |acc, step| step.apply(&acc))
    }
}

// ---------------------------------------------------------------------------
// Shape checks (used by tests and the CLI)
// ---------------------------------------------------------------------------

/// True if any node in the tree satisfies `pred`.
pub fn any_node(expr: &Expr, pred: &dyn Fn(&Expr) -> bool) -> bool {
    pred(expr)
        || match expr {
            Expr::Const(_) | Expr::Var(_) => false,
            Expr::Not(a) => any_node(a, pred),
            Expr::And(a, b) | Expr::Or(a, b) | Expr::Implies(a, b) => {
                any_node(a, pred) || any_node(b, pred)
            }
        }
}

pub fn has_or(expr: &Expr) -> bool {
    any_node(expr, &|e| matches!(e, Expr::Or(..)))
}

pub fn has_implies(expr: &Expr) -> bool {
    any_node(expr, &|e| matches!(e, Expr::Implies(..)))
}

/// True when every `!` sits directly on a variable.
pub fn is_nnf(expr: &Expr) -> bool {
    !any_node(
        expr,
        &|e| matches!(e, Expr::Not(inner) if !matches!(**inner, Expr::Var(_))),
    )
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equivalence::equivalent;
    use crate::parser::parse;

    fn p(s: &str) -> Expr {
        parse(s).unwrap_or_else(|e| panic!("test formula {s:?} failed to parse: {e}"))
    }

    /// A spread of formulas: every operator, nesting, constants, double
    /// negation, and negated compound formulas of each kind.
    const SAMPLES: &[&str] = &[
        "p",
        "!p",
        "!!p",
        "T",
        "!F",
        "p | q",
        "p & q",
        "p -> q",
        "!(p | q)",
        "!(p & q)",
        "!(p -> q)",
        "!!(p -> !q)",
        "p -> q -> r",
        "(p -> q) -> r",
        "(p | q) & (!p | r) -> q | r",
        "!(a & (b | !c)) | (c -> !(a | d))",
        "!(!(p | !q) & !(r -> T))",
        "(p -> q) & (q -> p) | !(p | q | r)",
    ];

    // --- exact shapes -----------------------------------------------------

    #[test]
    fn remove_or_shape() {
        assert_eq!(RemoveOr.apply(&p("p | q")), p("!(!p & !q)"));
    }

    #[test]
    fn remove_implies_shape() {
        assert_eq!(RemoveImplies.apply(&p("p -> q")), p("!p | q"));
    }

    #[test]
    fn remove_implies_handles_nesting() {
        // p -> (q -> r)  =>  !p | (!q | r)
        assert_eq!(RemoveImplies.apply(&p("p -> q -> r")), p("!p | (!q | r)"));
    }

    #[test]
    fn push_negation_de_morgan() {
        assert_eq!(PushNegation.apply(&p("!(p & q)")), p("!p | !q"));
        assert_eq!(PushNegation.apply(&p("!(p | q)")), p("!p & !q"));
    }

    #[test]
    fn push_negation_double_negation() {
        assert_eq!(PushNegation.apply(&p("!!p")), p("p"));
        assert_eq!(PushNegation.apply(&p("!!!p")), p("!p"));
    }

    #[test]
    fn push_negation_negated_implication() {
        assert_eq!(PushNegation.apply(&p("!(p -> q)")), p("p & !q"));
    }

    #[test]
    fn push_negation_folds_constants() {
        assert_eq!(PushNegation.apply(&p("!T")), Expr::Const(false));
        assert_eq!(PushNegation.apply(&p("!(p & F)")), p("!p | T"));
    }

    #[test]
    fn rewrites_leave_other_nodes_alone() {
        let e = p("p & !q");
        assert_eq!(RemoveOr.apply(&e), e);
        assert_eq!(RemoveImplies.apply(&e), e);
        assert_eq!(PushNegation.apply(&e), e);
    }

    // --- properties over every sample --------------------------------------

    #[test]
    fn every_rewrite_preserves_meaning() {
        let steps: Vec<Box<dyn Rewrite>> = vec![
            Box::new(RemoveOr),
            Box::new(RemoveImplies),
            Box::new(PushNegation),
        ];
        for s in SAMPLES {
            let original = p(s);
            for step in &steps {
                let rewritten = step.apply(&original);
                assert!(
                    equivalent(&original, &rewritten),
                    "{} changed the meaning of {s:?}: got {rewritten}",
                    step.name()
                );
            }
        }
    }

    #[test]
    fn remove_or_leaves_no_or() {
        for s in SAMPLES {
            assert!(!has_or(&RemoveOr.apply(&p(s))), "OR left in {s:?}");
        }
    }

    #[test]
    fn remove_implies_leaves_no_implies() {
        for s in SAMPLES {
            assert!(
                !has_implies(&RemoveImplies.apply(&p(s))),
                "-> left in {s:?}"
            );
        }
    }

    #[test]
    fn push_negation_reaches_nnf() {
        for s in SAMPLES {
            let out = PushNegation.apply(&p(s));
            assert!(is_nnf(&out), "{s:?} became {out}, which is not in NNF");
        }
    }

    #[test]
    fn push_negation_is_idempotent() {
        for s in SAMPLES {
            let once = PushNegation.apply(&p(s));
            assert_eq!(PushNegation.apply(&once), once, "for {s:?}");
        }
    }

    #[test]
    fn rewrites_do_not_modify_input() {
        let original = p("!(p | q) -> r");
        let snapshot = original.clone();
        let _ = RemoveOr.apply(&original);
        let _ = RemoveImplies.apply(&original);
        let _ = PushNegation.apply(&original);
        assert_eq!(original, snapshot);
    }

    // --- chaining ----------------------------------------------------------

    #[test]
    fn static_and_dynamic_chains_agree() {
        let static_chain = RemoveImplies.then(PushNegation).then(RemoveOr);
        let dynamic_chain = Pipeline::from_names("no-implies,nnf,no-or").unwrap();
        for s in SAMPLES {
            let e = p(s);
            assert_eq!(
                apply_static(&static_chain, &e),
                dynamic_chain.apply(&e),
                "for {s:?}"
            );
        }
    }

    #[test]
    fn no_implies_then_nnf_has_only_and_or_and_literals() {
        let pipeline = Pipeline::from_names("no-implies, nnf").unwrap();
        for s in SAMPLES {
            let original = p(s);
            let out = pipeline.apply(&original);
            assert!(!has_implies(&out) && is_nnf(&out), "{s:?} became {out}");
            assert!(equivalent(&original, &out));
        }
    }

    #[test]
    fn pipeline_records_each_step() {
        let pipeline = Pipeline::from_names("no-implies,nnf").unwrap();
        let (last, history) = pipeline.apply_with_steps(&p("!(p -> q)"));
        assert_eq!(pipeline.names(), vec!["no-implies", "nnf"]);
        assert_eq!(history[0], ("no-implies", p("!(!p | q)")));
        assert_eq!(history[1], ("nnf", p("p & !q")));
        assert_eq!(last, history[1].1);
    }

    #[test]
    fn unknown_step_name_is_an_error() {
        let err = Pipeline::from_names("no-or,bogus").err().unwrap();
        assert!(err.contains("bogus") && err.contains("no-implies"));
    }

    #[test]
    fn display_round_trips_through_parser() {
        for s in SAMPLES {
            for out in [p(s), RemoveOr.apply(&p(s)), PushNegation.apply(&p(s))] {
                assert_eq!(p(&out.to_string()), out, "printed as {out}");
            }
        }
    }
}
