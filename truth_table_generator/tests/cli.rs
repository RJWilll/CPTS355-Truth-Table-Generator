//! End-to-end tests: run the compiled binary the way a user would and check
//! what it prints and its exit status.
//!
//! Owned by Cayden (Transformer, CLI, and Integration Tests).

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_truth_table_generator"))
        .args(args)
        .output()
        .expect("failed to start the binary")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

// --- table -------------------------------------------------------------------

#[test]
fn table_prints_every_row_and_classifies() {
    let o = run(&["table", "p -> q"]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(
        stdout(&o),
        "\
p | q | p -> q
--+---+-------
F | F | T
F | T | T
T | F | F
T | T | T
p -> q is a contingency
"
    );
}

#[test]
fn table_recognises_tautology_and_contradiction() {
    let o = run(&["table", "p | !p", "p & !p"]);
    let out = stdout(&o);
    assert!(out.contains("p | !p is a tautology"), "{out}");
    assert!(out.contains("p & !p is a contradiction"), "{out}");
}

#[test]
fn table_has_two_to_the_n_rows() {
    let o = run(&["table", "a & b | c -> d"]);
    let rows = stdout(&o)
        .lines()
        .filter(|l| l.starts_with(['T', 'F']))
        .count();
    assert_eq!(rows, 16);
}

// --- equiv -------------------------------------------------------------------

#[test]
fn equiv_accepts_de_morgan() {
    let o = run(&["equiv", "!(p & q)", "!p | !q"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(stdout(&o).contains("\nequivalent\n"));
}

#[test]
fn equiv_reports_a_counterexample() {
    let o = run(&["equiv", "p -> q", "q -> p"]);
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    assert!(out.contains("not equivalent"), "{out}");
    assert!(
        out.contains("they differ when p = F, q = T: left is T, right is F"),
        "{out}"
    );
}

#[test]
fn equiv_handles_formulas_with_different_variables() {
    // q drops out of the left side, so the two match even though the
    // right side never mentions q.
    let o = run(&["equiv", "p | (q & !q)", "p"]);
    assert_eq!(o.status.code(), Some(0));
}

// --- rewrite -----------------------------------------------------------------

#[test]
fn rewrite_no_or() {
    let o = run(&["rewrite", "no-or", "p | q"]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(
        stdout(&o),
        "input  p | q\nno-or  !(!p & !q)\nequivalent to input: yes\n"
    );
}

#[test]
fn rewrite_no_implies() {
    let o = run(&["rewrite", "no-implies", "p -> q"]);
    assert!(stdout(&o).contains("no-implies  !p | q\n"));
}

#[test]
fn rewrite_chain_shows_each_step() {
    let o = run(&["rewrite", "no-implies,nnf", "!(a -> b) | !(c & d)"]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(
        stdout(&o),
        "\
input       !(a -> b) | !(c & d)
no-implies  !(!a | b) | !(c & d)
nnf         a & !b | (!c | !d)
equivalent to input: yes
"
    );
}

// --- errors ------------------------------------------------------------------

#[test]
fn parse_errors_point_at_the_problem() {
    let o = run(&["table", "p & | q"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stdout(&o).is_empty());
    let err = stderr(&o);
    assert!(err.starts_with("error: "), "{err}");
    assert!(err.contains("  p & | q\n      ^\n"), "{err}");
}

#[test]
fn unknown_rewrite_step_lists_valid_ones() {
    let o = run(&["rewrite", "cnf", "p"]);
    assert_eq!(o.status.code(), Some(2));
    let err = stderr(&o);
    assert!(err.contains("unknown rewrite 'cnf'"), "{err}");
    assert!(err.contains("no-or, no-implies, nnf"), "{err}");
}

#[test]
fn unknown_command_shows_usage() {
    let o = run(&["frobnicate"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("Usage:"));
}

#[test]
fn no_arguments_shows_usage() {
    let o = run(&[]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("Usage:"));
}
