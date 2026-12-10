//! Lexer and recursive descent parser.
//!
//! PLACEHOLDER — owned by Aiden (Lexer & Parser). Minimal version so the CLI
//! can read formulas. Cayden's code only relies on `parse` and `ParseError`.
//!
//! Grammar, one rule per precedence level, left recursion removed:
//!   implies := or ( "->" implies )?          right-associative
//!   or      := and ( "|" and )*
//!   and     := not ( "&" not )*
//!   not     := "!" not | atom
//!   atom    := IDENT | "T" | "F" | "(" implies ")"
//!
//! The grammar names the ASCII spelling of each token; the lexer also accepts
//! the Unicode and LaTeX spellings below and turns them into the same tokens.
//!
//! Accepted spellings:
//!
//! | Operator | ASCII   | Unicode     | LaTeX                                             |
//! |----------|---------|-------------|---------------------------------------------------|
//! | NOT      | `!` `~` | `¬`         | `\neg` `\lnot`                                    |
//! | AND      | `&`     | `∧`         | `\land` `\wedge`                                  |
//! | OR       | `\|`    | `∨`         | `\lor` `\vee`                                     |
//! | IMPLIES  | `->`    | `→` `⇒` `⊃` | `\to` `\rightarrow` `\Rightarrow` `\implies` `\supset` |
//! | true     | `T`     | `⊤`         | `\top`                                            |
//! | false    | `F`     | `⊥`         | `\bot`                                            |
//!
//! BICONDITIONAL (not enabled yet): the commented-out code marked `IFF` in
//! this file adds `<->`, `↔`, `⇔`, `\iff`, `\leftrightarrow` and
//! `\Leftrightarrow` as the loosest-binding operator, one level above implies:
//!   iff     := implies ( "<->" implies )*     left-associative
//! To turn it on, uncomment each `IFF` block, add an `Iff(Box<Expr>, Box<Expr>)`
//! variant and an `Expr::iff` constructor in `ast.rs`, and handle `Iff` in the
//! evaluator (`a == b`), in `Display` (precedence 0, printed as ` <-> `) and
//! in the rewrites in `transform.rs`.
//!
//! A LaTeX command is a backslash followed by letters, so `\neg p` needs the
//! space (`\negp` is read as the unknown command `\negp`), just as in LaTeX.

use crate::ast::Expr;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub message: String,
    /// Character offset in the input where the problem was found.
    pub position: usize,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at position {}", self.message, self.position)
    }
}

impl std::error::Error for ParseError {}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Ident(String),
    Const(bool),
    Not,
    And,
    Or,
    Implies,
    // IFF: Iff,
    LParen,
    RParen,
    End,
}

fn lex(input: &str) -> Result<Vec<(Tok, usize)>, ParseError> {
    let chars: Vec<char> = input.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        let tok = match c {
            ' ' | '\t' | '\n' | '\r' => {
                i += 1;
                continue;
            }
            '!' | '~' | '¬' => Tok::Not,
            '&' | '∧' => Tok::And,
            '|' | '∨' => Tok::Or,
            '→' | '⇒' | '⊃' => Tok::Implies,
            // IFF: '↔' | '⇔' => Tok::Iff,
            // IFF: "<->" is the only token that starts with '<', so this arm
            // cannot clash with "->".
            // '<' if chars.get(i + 1) == Some(&'-') && chars.get(i + 2) == Some(&'>') => {
            //     i += 2;
            //     Tok::Iff
            // }
            '⊤' => Tok::Const(true),
            '⊥' => Tok::Const(false),
            '\\' => {
                while i + 1 < chars.len() && chars[i + 1].is_ascii_alphabetic() {
                    i += 1;
                }
                let name: String = chars[start + 1..=i].iter().collect();
                latex_command(&name).ok_or_else(|| ParseError {
                    message: if name.is_empty() {
                        "expected a LaTeX command name after '\\'".to_string()
                    } else {
                        format!("unknown LaTeX command '\\{name}'")
                    },
                    position: start,
                })?
            }
            '(' => Tok::LParen,
            ')' => Tok::RParen,
            '-' if chars.get(i + 1) == Some(&'>') => {
                i += 1;
                Tok::Implies
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                while i + 1 < chars.len()
                    && (chars[i + 1].is_ascii_alphanumeric() || chars[i + 1] == '_')
                {
                    i += 1;
                }
                Tok::Ident(chars[start..=i].iter().collect())
            }
            other => {
                return Err(ParseError {
                    message: format!("unexpected character '{other}'"),
                    position: start,
                });
            }
        };
        toks.push((tok, start));
        i += 1;
    }
    toks.push((Tok::End, chars.len()));
    Ok(toks)
}

/// Maps a LaTeX command name (without the backslash) to its token.
fn latex_command(name: &str) -> Option<Tok> {
    Some(match name {
        "neg" | "lnot" => Tok::Not,
        "land" | "wedge" => Tok::And,
        "lor" | "vee" => Tok::Or,
        "to" | "rightarrow" | "Rightarrow" | "implies" | "supset" => Tok::Implies,
        // IFF: "iff" | "leftrightarrow" | "Leftrightarrow" => Tok::Iff,
        "top" => Tok::Const(true),
        "bot" => Tok::Const(false),
        _ => return None,
    })
}

struct Parser {
    toks: Vec<(Tok, usize)>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Tok {
        &self.toks[self.pos].0
    }
    fn here(&self) -> usize {
        self.toks[self.pos].1
    }
    fn bump(&mut self) -> Tok {
        let t = self.toks[self.pos].0.clone();
        if t != Tok::End {
            self.pos += 1;
        }
        t
    }
    fn error(&self, message: &str) -> ParseError {
        ParseError {
            message: message.to_string(),
            position: self.here(),
        }
    }

    // IFF: new lowest precedence level, above implies.
    // fn iff(&mut self) -> Result<Expr, ParseError> {
    //     let mut lhs = self.implies()?;
    //     while *self.peek() == Tok::Iff {
    //         self.bump();
    //         lhs = Expr::iff(lhs, self.implies()?);
    //     }
    //     Ok(lhs)
    // }

    fn implies(&mut self) -> Result<Expr, ParseError> {
        let lhs = self.or()?;
        if *self.peek() == Tok::Implies {
            self.bump();
            let rhs = self.implies()?;
            return Ok(Expr::implies(lhs, rhs));
        }
        Ok(lhs)
    }
    fn or(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.and()?;
        while *self.peek() == Tok::Or {
            self.bump();
            lhs = Expr::or(lhs, self.and()?);
        }
        Ok(lhs)
    }
    fn and(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.not()?;
        while *self.peek() == Tok::And {
            self.bump();
            lhs = Expr::and(lhs, self.not()?);
        }
        Ok(lhs)
    }
    fn not(&mut self) -> Result<Expr, ParseError> {
        if *self.peek() == Tok::Not {
            self.bump();
            return Ok(Expr::not(self.not()?));
        }
        self.atom()
    }
    fn atom(&mut self) -> Result<Expr, ParseError> {
        match self.peek().clone() {
            Tok::Ident(name) => {
                self.bump();
                Ok(match name.as_str() {
                    "T" => Expr::Const(true),
                    "F" => Expr::Const(false),
                    _ => Expr::Var(name),
                })
            }
            Tok::Const(b) => {
                self.bump();
                Ok(Expr::Const(b))
            }
            Tok::LParen => {
                self.bump();
                let e = self.implies()?; // IFF: change to self.iff()?
                if *self.peek() != Tok::RParen {
                    return Err(self.error("expected ')'"));
                }
                self.bump();
                Ok(e)
            }
            Tok::End => Err(self.error("unexpected end of formula")),
            _ => Err(self.error("expected a variable, T, F, '!' or '('")),
        }
    }
}

/// Parses one formula. Fails if anything is left over after it.
pub fn parse(input: &str) -> Result<Expr, ParseError> {
    let mut p = Parser {
        toks: lex(input)?,
        pos: 0,
    };
    let e = p.implies()?; // IFF: change to p.iff()?
    if *p.peek() != Tok::End {
        return Err(p.error("unexpected token after formula"));
    }
    Ok(e)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(a: &str, b: &str) {
        assert_eq!(parse(a).unwrap(), parse(b).unwrap(), "{a:?} vs {b:?}");
    }

    #[test]
    fn unicode_operators() {
        same("¬p", "!p");
        same("p ∧ q", "p & q");
        same("p ∨ q", "p | q");
        same("p → q", "p -> q");
        same("p ⇒ q", "p -> q");
        same("p ⊃ q", "p -> q");
        same("⊤ ∧ ⊥", "T & F");
        same("¬(p∧q)→¬p∨¬q", "!(p & q) -> !p | !q");
    }

    #[test]
    fn latex_operators() {
        same("\\neg p", "!p");
        same("\\lnot p", "!p");
        same("p \\land q", "p & q");
        same("p \\wedge q", "p & q");
        same("p \\lor q", "p | q");
        same("p \\vee q", "p | q");
        for arrow in ["to", "rightarrow", "Rightarrow", "implies", "supset"] {
            same(&format!("p \\{arrow} q"), "p -> q");
        }
        same("\\top \\land \\bot", "T & F");
        same("\\neg(p\\land q)\\to\\neg p\\lor\\neg q", "!(p & q) -> !p | !q");
    }

    #[test]
    fn spellings_can_be_mixed() {
        same("¬p \\lor q -> r", "!p | q -> r");
    }

    #[test]
    fn unknown_latex_command_points_at_backslash() {
        let err = parse("p \\iff q").unwrap_err();
        assert_eq!(err.message, "unknown LaTeX command '\\iff'");
        assert_eq!(err.position, 2);
    }

    #[test]
    fn latex_command_needs_a_name() {
        let err = parse("p \\ q").unwrap_err();
        assert_eq!(err.position, 2);
    }

    #[test]
    fn latex_command_swallows_following_letters() {
        assert_eq!(parse("\\negp").unwrap_err().message, "unknown LaTeX command '\\negp'");
    }

    #[test]
    fn positions_count_characters_not_bytes() {
        // '¬' and '∧' are multi-byte in UTF-8 but one character each.
        let err = parse("¬p ∧ )").unwrap_err();
        assert_eq!(err.position, 5);
    }
}
