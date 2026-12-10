# CPTS355-Truth-Table-Generator
Truth Table Generator is a Rust program which reads propositional logic formulas, prints a complete truth table, and classifies each formula as a tautology, contradiction, or contingency. In addition, it checks whether two formulas are logically equivalent and rewrites formulas into equivalent forms.

## Running it

```sh
cd truth_table_generator
cargo run -- table 'p -> q'
cargo run -- equiv '!(p & q)' '!p | !q'
cargo run -- rewrite no-implies,nnf '!(p -> q)'
cargo test
```

Quote each formula so the shell leaves `|`, `&` and `!` alone.

| Command | What it does |
|---|---|
| `table <formula> [<formula> ...]` | Truth table for each formula, then its classification |
| `equiv <f1> <f2>` | Says whether the two formulas are equivalent; if not, shows an assignment where they differ |
| `rewrite <steps> <formula>` | Applies the comma-separated steps in order, prints the formula after each, and confirms the result is equivalent |

Rewrite steps:

| Step | Rule |
|---|---|
| `no-or` | `a \| b` becomes `!(!a & !b)` |
| `no-implies` | `a -> b` becomes `!a \| b` |
| `nnf` | pushes every `!` down onto a variable (De Morgan's laws, `!!a` becomes `a`) |

Formula syntax, tightest-binding first: `!a` (or `~a`), `a & b`, `a | b`, `a -> b`. `->` groups to the right. Constants are `T` and `F`.

Each operator can also be written in Unicode or as a LaTeX command, and spellings can be mixed in one formula:

| Operator | ASCII | Unicode | LaTeX |
|---|---|---|---|
| NOT | `!` `~` | `¬` | `\neg` `\lnot` |
| AND | `&` | `∧` | `\land` `\wedge` |
| OR | `\|` | `∨` | `\lor` `\vee` |
| IMPLIES | `->` | `→` `⇒` `⊃` | `\to` `\rightarrow` `\Rightarrow` `\implies` `\supset` |
| true | `T` | `⊤` | `\top` |
| false | `F` | `⊥` | `\bot` |

```sh
cargo run -- table '¬(p ∧ q) → ¬p ∨ ¬q'
cargo run -- equiv '\neg(p \land q)' '\neg p \lor \neg q'
```

A LaTeX command ends at the first non-letter, so write `\neg p`, not `\negp`. Single quotes keep the shell from touching the backslashes.

Exit status: `0` success, `1` formulas not equivalent (`equiv` only), `2` bad input.

## Layout

| File | Owner | Contents |
|---|---|---|
| `src/parser.rs` | Aiden | Lexer and recursive descent parser |
| `src/ast.rs` | Reed | Shared `Expr` type and printing |
| `src/evaluator.rs` | Reed | Evaluates a formula under one assignment |
| `src/table.rs` | Isaac | Truth tables and classification |
| `src/equivalence.rs` | Isaac | Equivalence checking |
| `src/transform.rs` | Cayden | Rewrites, chained with static (generics) and dynamic (trait objects) dispatch |
| `src/cli.rs`, `src/main.rs` | Cayden | Command-line front end |
| `tests/` | Cayden | End-to-end tests of the whole pipeline |

### Placeholder modules

`parser`, `ast`, `evaluator`, `table` and `equivalence` are minimal temporary versions so the program runs end to end. Each one is marked `PLACEHOLDER` at the top. When you replace one with your version:

- Keep the public names that other modules use: `parser::parse` and `ParseError` (with `position`); the `Expr` variants and `Display`; `evaluator::eval`; `table::TruthTable` and `Classification`; `equivalence::check` and `equivalent`. If you rename something, update the callers in the same commit.
- Run `cargo test`. The tests in `tests/` exercise every module together and should still pass.
