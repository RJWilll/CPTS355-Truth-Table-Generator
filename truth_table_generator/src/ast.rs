use std::fmt;

pub trait Ast: Sized {
    fn children(&self) -> Vec<&Self>;

    fn node_count(&self) -> usize {
        1 + self.children().iter().map(|c| c.node_count()).sum::<usize>()
    }

    fn depth(&self) -> usize {
        1 + self.children().iter().map(|c| c.depth()).max().unwrap_or(0)
    }

    fn walk(&self, visit: &mut dyn FnMut(&Self)) {
        visit(self);
        for child in self.children() {
            child.walk(visit);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Const(bool),
    Var(String),
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Implies(Box<Expr>, Box<Expr>),
}

impl Ast for Expr {
    fn children(&self) -> Vec<&Expr> {
        match self {
            Expr::Const(_) | Expr::Var(_) => vec![],
            Expr::Not(a) => vec![a],
            Expr::And(a, b) | Expr::Or(a, b) | Expr::Implies(a, b) => vec![a, b],
        }
    }
}

impl Expr {
    pub fn var(name: &str) -> Expr {
        Expr::Var(name.to_string())
    }
    #[allow(clippy::should_implement_trait)]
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

    fn precedence(&self) -> u8 {
        match self {
            Expr::Const(_) | Expr::Var(_) | Expr::Not(_) => 4,
            Expr::And(..) => 3,
            Expr::Or(..) => 2,
            Expr::Implies(..) => 1,
        }
    }

    pub fn variables(&self) -> Vec<String> {
        let mut out = Vec::new();
        self.walk(&mut |node| {
            if let Expr::Var(v) = node
                && !out.contains(v)
            {
                out.push(v.clone());
            }
        });
        out.sort();
        out
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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
            Expr::Implies(a, b) => {
                child(f, a, 2)?;
                write!(f, " -> ")?;
                child(f, b, 1)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Expr {
        Expr::implies(
            Expr::and(Expr::var("p"), Expr::var("q")),
            Expr::not(Expr::var("p")),
        )
    }

    #[test]
    fn leaves_have_no_children() {
        assert!(Expr::var("p").children().is_empty());
        assert!(Expr::Const(true).children().is_empty());
    }

    #[test]
    fn children_are_left_to_right() {
        let e = Expr::and(Expr::var("p"), Expr::var("q"));
        assert_eq!(e.children(), vec![&Expr::var("p"), &Expr::var("q")]);
    }

    #[test]
    fn node_count_and_depth() {
        let e = sample();
        assert_eq!(e.node_count(), 6);
        assert_eq!(e.depth(), 3);
        assert_eq!(Expr::var("p").node_count(), 1);
        assert_eq!(Expr::var("p").depth(), 1);
    }

    #[test]
    fn walk_is_pre_order() {
        let mut seen = Vec::new();
        sample().walk(&mut |n| seen.push(n.to_string()));
        assert_eq!(seen, vec!["p & q -> !p", "p & q", "p", "q", "!p", "p"]);
    }

    #[test]
    fn variables_are_sorted_and_distinct() {
        let e = Expr::or(Expr::var("q"), Expr::and(Expr::var("p"), Expr::var("q")));
        assert_eq!(e.variables(), vec!["p", "q"]);
        assert!(Expr::Const(true).variables().is_empty());
    }

    #[test]
    fn display_adds_only_needed_parens() {
        assert_eq!(sample().to_string(), "p & q -> !p");
        let e = Expr::and(Expr::or(Expr::var("p"), Expr::var("q")), Expr::var("r"));
        assert_eq!(e.to_string(), "(p | q) & r");
        let right = Expr::and(Expr::var("p"), Expr::and(Expr::var("q"), Expr::var("r")));
        assert_eq!(right.to_string(), "p & (q & r)");
    }

    #[test]
    fn display_implication_is_right_associative() {
        let right = Expr::implies(Expr::var("a"), Expr::implies(Expr::var("b"), Expr::var("c")));
        let left = Expr::implies(Expr::implies(Expr::var("a"), Expr::var("b")), Expr::var("c"));
        assert_eq!(right.to_string(), "a -> b -> c");
        assert_eq!(left.to_string(), "(a -> b) -> c");
    }

    #[test]
    fn clone_is_deep_and_equal() {
        let e = sample();
        assert_eq!(e.clone(), e);
    }
}