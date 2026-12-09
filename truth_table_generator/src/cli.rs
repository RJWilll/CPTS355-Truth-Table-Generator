//! Command-line front end.
//!
//! Owned by Cayden (Transformer, CLI, and Integration Tests).
//!
//! The pipeline for every command is: text --parser--> Expr --> work --> text.
//! `run` returns what to print instead of printing it, so it can be tested
//! without spawning a process.

use crate::ast::Expr;
use crate::equivalence::{Equivalence, check};
use crate::parser::{ParseError, parse};
use crate::table::TruthTable;
use crate::transform::{Pipeline, STEP_NAMES};

/// Exit codes, following the `diff` convention.
pub const EXIT_OK: i32 = 0;
/// `equiv` found the formulas are not equivalent.
pub const EXIT_DIFFERENT: i32 = 1;
/// Bad arguments or a formula that does not parse.
pub const EXIT_ERROR: i32 = 2;

/// What the program should print and the code it should exit with.
#[derive(Debug, PartialEq)]
pub struct Outcome {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

impl Outcome {
    fn ok(stdout: String) -> Outcome {
        Outcome {
            stdout,
            stderr: String::new(),
            code: EXIT_OK,
        }
    }
    fn error(stderr: String) -> Outcome {
        Outcome {
            stdout: String::new(),
            stderr,
            code: EXIT_ERROR,
        }
    }
}

pub fn usage() -> String {
    format!(
        "\
Usage:
  truth_table_generator table <formula> [<formula> ...]
      Print each formula's truth table and classify it as a
      tautology, contradiction, or contingency.

  truth_table_generator equiv <formula1> <formula2>
      Check whether two formulas are logically equivalent. If not,
      show an assignment where they differ.

  truth_table_generator rewrite <steps> <formula>
      Rewrite a formula into an equivalent form. <steps> is a
      comma-separated list applied in order, from: {steps}
        no-or       a | b   becomes  !(!a & !b)
        no-implies  a -> b  becomes  !a | b
        nnf         push every ! down onto a variable (De Morgan)

Formula syntax:
  variables  letters, digits, _ (starting with a letter or _)
  constants  T  F
  operators  !a (or ~a)   a & b   a | b   a -> b   (tightest first)
  -> groups to the right: a -> b -> c means a -> (b -> c)

Wrap formulas in quotes so the shell leaves |, & and ! alone:
  truth_table_generator table 'p -> q'

Exit status: 0 success, 1 formulas not equivalent (equiv), 2 error.
",
        steps = STEP_NAMES.join(", ")
    )
}

/// Runs the program on its arguments (not including the program name).
pub fn run(args: &[String]) -> Outcome {
    let Some((command, rest)) = args.split_first() else {
        return Outcome::error(usage());
    };
    match command.as_str() {
        "table" => cmd_table(rest),
        "equiv" => cmd_equiv(rest),
        "rewrite" => cmd_rewrite(rest),
        "help" | "-h" | "--help" => Outcome::ok(usage()),
        other => Outcome::error(format!("error: unknown command '{other}'\n\n{}", usage())),
    }
}

/// Parses `input`, turning a parse error into a message that points at the
/// spot where it went wrong.
fn parse_formula(input: &str) -> Result<Expr, String> {
    parse(input).map_err(|e| describe_parse_error(input, &e))
}

/// Formats a parse error with the formula and a caret under the problem:
///
/// ```text
/// error: expected ')' at position 6
///   (p & q
///         ^
/// ```
pub fn describe_parse_error(input: &str, err: &ParseError) -> String {
    format!("error: {err}\n  {input}\n  {}^\n", " ".repeat(err.position))
}

fn wrong_arg_count(command: &str, expected: &str) -> Outcome {
    Outcome::error(format!(
        "error: '{command}' expects {expected}\nRun with --help for usage.\n"
    ))
}

fn cmd_table(formulas: &[String]) -> Outcome {
    if formulas.is_empty() {
        return wrong_arg_count("table", "at least one formula");
    }
    let mut out = String::new();
    for (i, text) in formulas.iter().enumerate() {
        let expr = match parse_formula(text) {
            Ok(e) => e,
            Err(msg) => return Outcome::error(msg),
        };
        if i > 0 {
            out.push('\n');
        }
        let table = TruthTable::new(&expr);
        out.push_str(&table.render(&expr.to_string()));
        out.push_str(&format!("{expr} is a {}\n", table.classify()));
    }
    Outcome::ok(out)
}

fn cmd_equiv(args: &[String]) -> Outcome {
    let [left, right] = args else {
        return wrong_arg_count("equiv", "exactly two formulas");
    };
    let (a, b) = match (parse_formula(left), parse_formula(right)) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(msg), _) | (_, Err(msg)) => return Outcome::error(msg),
    };
    match check(&a, &b) {
        Equivalence::Equivalent => Outcome::ok(format!("{a}  ≡  {b}\nequivalent\n")),
        Equivalence::Differs(env) => {
            let mut vars: Vec<_> = env.iter().collect();
            vars.sort();
            let shown: Vec<String> = vars
                .iter()
                .map(|(v, b)| format!("{v} = {}", if **b { "T" } else { "F" }))
                .collect();
            let value = |e: &Expr| {
                if crate::evaluator::eval(e, &env) {
                    "T"
                } else {
                    "F"
                }
            };
            Outcome {
                stdout: format!(
                    "{a}  ≢  {b}\nnot equivalent\nthey differ when {}: left is {}, right is {}\n",
                    shown.join(", "),
                    value(&a),
                    value(&b),
                ),
                stderr: String::new(),
                code: EXIT_DIFFERENT,
            }
        }
    }
}

fn cmd_rewrite(args: &[String]) -> Outcome {
    let [steps, formula] = args else {
        return wrong_arg_count("rewrite", "a list of steps and one formula");
    };
    let pipeline = match Pipeline::from_names(steps) {
        Ok(p) => p,
        Err(msg) => return Outcome::error(format!("error: {msg}\n")),
    };
    let expr = match parse_formula(formula) {
        Ok(e) => e,
        Err(msg) => return Outcome::error(msg),
    };

    let (result, history) = pipeline.apply_with_steps(&expr);

    // Line the formulas up after the longest label.
    let width = history
        .iter()
        .map(|(name, _)| name.len())
        .max()
        .unwrap_or(0)
        .max("input".len());
    let mut out = format!("{:<width$}  {expr}\n", "input");
    for (name, step_result) in &history {
        out.push_str(&format!("{name:<width$}  {step_result}\n"));
    }

    // Every rewrite is supposed to keep the meaning; confirm it with the
    // equivalence checker rather than trusting it.
    match check(&expr, &result) {
        Equivalence::Equivalent => out.push_str("equivalent to input: yes\n"),
        Equivalence::Differs(_) => {
            return Outcome {
                stdout: out,
                stderr: "internal error: rewrite changed the formula's meaning\n".into(),
                code: EXIT_ERROR,
            };
        }
    }
    Outcome::ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_strs(args: &[&str]) -> Outcome {
        run(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn no_arguments_prints_usage_as_error() {
        let o = run_strs(&[]);
        assert_eq!(o.code, EXIT_ERROR);
        assert!(o.stderr.contains("Usage:"));
    }

    #[test]
    fn help_goes_to_stdout() {
        let o = run_strs(&["--help"]);
        assert_eq!(o.code, EXIT_OK);
        assert!(o.stdout.contains("rewrite <steps> <formula>"));
    }

    #[test]
    fn parse_error_points_at_position() {
        let o = run_strs(&["table", "(p & q"]);
        assert_eq!(o.code, EXIT_ERROR);
        assert_eq!(
            o.stderr,
            "error: expected ')' at position 6\n  (p & q\n        ^\n"
        );
    }

    #[test]
    fn wrong_argument_counts() {
        assert_eq!(run_strs(&["table"]).code, EXIT_ERROR);
        assert_eq!(run_strs(&["equiv", "p"]).code, EXIT_ERROR);
        assert_eq!(run_strs(&["equiv", "p", "q", "r"]).code, EXIT_ERROR);
        assert_eq!(run_strs(&["rewrite", "nnf"]).code, EXIT_ERROR);
    }

    #[test]
    fn rewrite_lists_each_step() {
        let o = run_strs(&["rewrite", "no-implies,nnf", "!(p -> q)"]);
        assert_eq!(
            o.stdout,
            "input       !(p -> q)\n\
             no-implies  !(!p | q)\n\
             nnf         p & !q\n\
             equivalent to input: yes\n"
        );
    }
}
