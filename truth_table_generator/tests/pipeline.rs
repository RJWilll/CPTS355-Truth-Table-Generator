//! Integration tests across modules: parser -> transformer -> table and
//! equivalence checker, through the library's public API.
//!
//! Owned by Cayden (Transformer, CLI, and Integration Tests). These are the
//! tests to re-run when teammates' real modules replace the placeholders.

use truth_table_generator::equivalence::equivalent;
use truth_table_generator::parser::parse;
use truth_table_generator::table::{Classification, TruthTable};
use truth_table_generator::transform::{
    Pipeline, PushNegation, RemoveImplies, RemoveOr, Rewrite, STEP_NAMES, has_implies, has_or,
    is_nnf,
};

const FORMULAS: &[&str] = &[
    "p",
    "p | !p",
    "p & !p",
    "!(p | q) -> !p & !q",
    "(p -> q) & (q -> r) -> (p -> r)",
    "!(!(a | b) | !(c -> d))",
    "(x1 | x2) & (!x1 | x3) & (!x2 | !x3)",
    "a -> b -> c -> a",
    "!!(p -> !(q | !r)) & T | F",
];

/// Every ordering of every non-empty subset of steps, up to length 3,
/// including repeats like "nnf,nnf".
fn all_pipelines() -> Vec<String> {
    let mut specs: Vec<String> = STEP_NAMES.iter().map(|s| s.to_string()).collect();
    for _ in 0..2 {
        let longer: Vec<String> = specs
            .iter()
            .flat_map(|s| STEP_NAMES.iter().map(move |n| format!("{s},{n}")))
            .collect();
        specs.extend(longer);
    }
    specs.sort();
    specs.dedup();
    specs
}

#[test]
fn every_pipeline_preserves_meaning_on_every_formula() {
    let pipelines = all_pipelines();
    assert_eq!(pipelines.len(), 3 + 9 + 27);
    for spec in &pipelines {
        let pipeline = Pipeline::from_names(spec).unwrap();
        for f in FORMULAS {
            let original = parse(f).unwrap();
            let rewritten = pipeline.apply(&original);
            assert!(
                equivalent(&original, &rewritten),
                "pipeline {spec} changed {f:?} into {rewritten}"
            );
        }
    }
}

#[test]
fn rewriting_keeps_the_classification() {
    for f in FORMULAS {
        let original = parse(f).unwrap();
        let before = TruthTable::new(&original).classify();
        for step in [&RemoveOr as &dyn Rewrite, &RemoveImplies, &PushNegation] {
            let after = TruthTable::new(&step.apply(&original)).classify();
            assert_eq!(
                before,
                after,
                "{} changed the classification of {f:?}",
                step.name()
            );
        }
    }
}

#[test]
fn known_classifications() {
    let cases = [
        ("p | !p", Classification::Tautology),
        ("p & !p", Classification::Contradiction),
        ("(p -> q) & (q -> r) -> (p -> r)", Classification::Tautology),
        ("p -> q", Classification::Contingency),
    ];
    for (f, expected) in cases {
        assert_eq!(
            TruthTable::new(&parse(f).unwrap()).classify(),
            expected,
            "{f}"
        );
    }
}

#[test]
fn final_step_guarantees_hold_after_any_prefix() {
    // Whatever runs first, the last step's promise must hold at the end.
    for spec in all_pipelines() {
        let pipeline = Pipeline::from_names(&spec).unwrap();
        let last = spec.rsplit(',').next().unwrap();
        for f in FORMULAS {
            let out = pipeline.apply(&parse(f).unwrap());
            match last {
                "no-or" => assert!(!has_or(&out), "{spec} on {f:?} -> {out}"),
                "no-implies" => assert!(!has_implies(&out), "{spec} on {f:?} -> {out}"),
                "nnf" => assert!(is_nnf(&out), "{spec} on {f:?} -> {out}"),
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn rewritten_output_parses_back_to_the_same_tree() {
    let pipeline = Pipeline::from_names("no-implies,nnf,no-or").unwrap();
    for f in FORMULAS {
        let out = pipeline.apply(&parse(f).unwrap());
        assert_eq!(parse(&out.to_string()).unwrap(), out, "printed as {out}");
    }
}
