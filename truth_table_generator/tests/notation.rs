//! Tests for the Unicode and LaTeX spellings of the operators, through the
//! library API and through the compiled binary.
//!
//! Every formula here has an ASCII twin. The parser should build the same tree
//! for both, so everything downstream (tables, equivalence, rewrites, output)
//! must behave exactly as it does for the ASCII spelling.

use std::process::{Command, Output};
use truth_table_generator::equivalence::equivalent;
use truth_table_generator::parser::parse;
use truth_table_generator::table::{Classification, TruthTable};
use truth_table_generator::transform::Pipeline;

/// (Unicode or LaTeX spelling, ASCII spelling)
const TWINS: &[(&str, &str)] = &[
    // Unicode
    ("¬p", "!p"),
    ("p ∧ q", "p & q"),
    ("p ∨ q", "p | q"),
    ("p → q", "p -> q"),
    ("p ⇒ q", "p -> q"),
    ("p ⊃ q", "p -> q"),
    ("⊤", "T"),
    ("⊥", "F"),
    ("¬(p∧q)→¬p∨¬q", "!(p & q) -> !p | !q"),
    // LaTeX
    (r"\neg p", "!p"),
    (r"\lnot p", "!p"),
    (r"p \land q", "p & q"),
    (r"p \wedge q", "p & q"),
    (r"p \lor q", "p | q"),
    (r"p \vee q", "p | q"),
    (r"p \to q", "p -> q"),
    (r"p \rightarrow q", "p -> q"),
    (r"p \Rightarrow q", "p -> q"),
    (r"p \implies q", "p -> q"),
    (r"p \supset q", "p -> q"),
    (r"\top", "T"),
    (r"\bot", "F"),
    // A command ends at the first non-letter, so no space is needed before
    // '(' or after a command that is followed by one.
    (r"\neg(p\land q)\to\neg p\lor\neg q", "!(p & q) -> !p | !q"),
    // Mixed spellings in one formula
    (r"¬p \lor q -> r", "!p | q -> r"),
    (r"(p ∧ \neg q) | (\top → r)", "(p & !q) | (T -> r)"),
];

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

// --- parser, through the library ---------------------------------------------

#[test]
fn every_spelling_parses_to_the_same_tree_as_ascii() {
    for (fancy, ascii) in TWINS {
        assert_eq!(
            parse(fancy).unwrap(),
            parse(ascii).unwrap(),
            "{fancy:?} vs {ascii:?}"
        );
    }
}

#[test]
fn precedence_is_the_same_in_every_spelling() {
    // AND binds tighter than OR, OR tighter than IMPLIES, NOT tightest.
    let expected = parse("!p | q & r -> s").unwrap();
    for f in [
        "¬p ∨ q ∧ r → s",
        r"\neg p \lor q \land r \to s",
        r"\lnot p \vee q \wedge r \implies s",
    ] {
        assert_eq!(parse(f).unwrap(), expected, "{f:?}");
    }
}

#[test]
fn implication_groups_to_the_right_in_every_spelling() {
    let expected = parse("a -> (b -> c)").unwrap();
    for f in ["a → b → c", "a ⇒ b ⊃ c", r"a \to b \Rightarrow c"] {
        assert_eq!(parse(f).unwrap(), expected, "{f:?}");
    }
}

#[test]
fn to_and_top_are_different_commands() {
    // \to is a prefix of \top; the lexer must read the whole name.
    assert_eq!(parse(r"\top \to p").unwrap(), parse("T -> p").unwrap());
}

#[test]
fn printed_form_is_ascii_and_parses_back() {
    for (fancy, ascii) in TWINS {
        let e = parse(fancy).unwrap();
        let printed = e.to_string();
        assert!(printed.is_ascii(), "{fancy:?} printed as {printed:?}");
        assert_eq!(parse(&printed).unwrap(), parse(ascii).unwrap());
    }
}

#[test]
fn classification_matches_ascii() {
    for (fancy, ascii) in TWINS {
        assert_eq!(
            TruthTable::new(&parse(fancy).unwrap()).classify(),
            TruthTable::new(&parse(ascii).unwrap()).classify(),
            "{fancy:?}"
        );
    }
}

#[test]
fn known_classifications_in_unicode_and_latex() {
    let cases = [
        ("p ∨ ¬p", Classification::Tautology),
        ("p ∧ ¬p", Classification::Contradiction),
        ("p → q", Classification::Contingency),
        (r"p \lor \neg p", Classification::Tautology),
        (r"p \land \lnot p", Classification::Contradiction),
        (r"(p \to q) \land (q \to r) \to (p \to r)", Classification::Tautology),
        ("⊤", Classification::Tautology),
        (r"\bot", Classification::Contradiction),
    ];
    for (f, want) in cases {
        assert_eq!(TruthTable::new(&parse(f).unwrap()).classify(), want, "{f:?}");
    }
}

#[test]
fn equivalent_across_spellings() {
    assert!(equivalent(
        &parse("¬(p ∧ q)").unwrap(),
        &parse(r"\neg p \lor \neg q").unwrap()
    ));
    assert!(!equivalent(
        &parse("p → q").unwrap(),
        &parse(r"q \to p").unwrap()
    ));
}

#[test]
fn rewrites_match_ascii() {
    let pipeline = Pipeline::from_names("no-implies,nnf").unwrap();
    for (fancy, ascii) in TWINS {
        assert_eq!(
            pipeline.apply(&parse(fancy).unwrap()),
            pipeline.apply(&parse(ascii).unwrap()),
            "{fancy:?}"
        );
    }
}

// --- parse errors ------------------------------------------------------------

#[test]
fn unknown_latex_command_is_rejected_at_the_backslash() {
    for (f, pos, name) in [
        (r"p \iff q", 2, r"\iff"),
        (r"\negp", 0, r"\negp"),
        (r"\topx", 0, r"\topx"),
        (r"p \AND q", 2, r"\AND"),
    ] {
        let err = parse(f).unwrap_err();
        assert_eq!(err.position, pos, "{f:?}");
        assert_eq!(err.message, format!("unknown LaTeX command '{name}'"), "{f:?}");
    }
}

#[test]
fn lone_backslash_is_rejected() {
    for (f, pos) in [(r"\", 0), (r"p \ q", 2), (r"p \& q", 2), (r"\(p)", 0)] {
        assert_eq!(parse(f).unwrap_err().position, pos, "{f:?}");
    }
}

#[test]
fn unicode_operator_in_the_wrong_place() {
    // Missing operand: the error is at the end / the stray token.
    assert_eq!(parse("p ∧").unwrap_err().position, 3);
    assert_eq!(parse("∨ q").unwrap_err().position, 0);
    assert_eq!(parse("p ¬ q").unwrap_err().position, 2);
}

#[test]
fn unsupported_unicode_is_still_an_error() {
    // Not accepted (yet): biconditional, XOR, NAND.
    for (f, pos) in [("p ↔ q", 2), ("p ⊕ q", 2), ("p ↑ q", 2)] {
        let err = parse(f).unwrap_err();
        assert_eq!(err.position, pos, "{f:?}");
        assert!(err.message.starts_with("unexpected character"), "{f:?}");
    }
}

#[test]
fn error_positions_count_characters_not_bytes() {
    // '¬', '∧' and '→' are 2-3 bytes each in UTF-8.
    assert_eq!(parse("¬p ∧ )").unwrap_err().position, 5);
    assert_eq!(parse("p → q → )").unwrap_err().position, 8);
}

// --- command line ------------------------------------------------------------

#[test]
fn cli_table_accepts_unicode_and_prints_ascii() {
    let o = run(&["table", "p → q"]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(stdout(&o), stdout(&run(&["table", "p -> q"])));
}

#[test]
fn cli_table_accepts_latex_and_prints_ascii() {
    let o = run(&["table", r"p \land \neg q"]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(stdout(&o), stdout(&run(&["table", "p & !q"])));
}

#[test]
fn cli_table_classifies_unicode_and_latex() {
    let o = run(&["table", "p ∨ ¬p", r"p \wedge \lnot p"]);
    let out = stdout(&o);
    assert!(out.contains("p | !p is a tautology"), "{out}");
    assert!(out.contains("p & !p is a contradiction"), "{out}");
}

#[test]
fn cli_equiv_across_spellings() {
    let o = run(&["equiv", "¬(p ∧ q)", r"\neg p \lor \neg q"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(stdout(&o).contains("\nequivalent\n"));

    let o = run(&["equiv", "p ⇒ q", r"q \implies p"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("not equivalent"));
}

#[test]
fn cli_rewrite_accepts_unicode() {
    let o = run(&["rewrite", "no-implies", "p → q"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(stdout(&o).contains("no-implies  !p | q\n"));
}

#[test]
fn cli_unknown_latex_command_points_at_backslash() {
    let o = run(&["table", r"p \iff q"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stdout(&o).is_empty());
    let err = stderr(&o);
    assert!(err.contains(r"unknown LaTeX command '\iff'"), "{err}");
    assert!(err.contains("  p \\iff q\n    ^\n"), "{err}");
}

#[test]
fn cli_caret_lines_up_after_unicode() {
    let o = run(&["table", "¬p ∧ )"]);
    assert_eq!(o.status.code(), Some(2));
    let err = stderr(&o);
    assert!(err.contains("  ¬p ∧ )\n       ^\n"), "{err}");
}
