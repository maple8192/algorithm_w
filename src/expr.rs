use std::fmt::Display;

#[derive(Debug)]
pub enum Expr<'a> {
    Var(&'a str),
    App(Box<Expr<'a>>, Box<Expr<'a>>),
    Abs(&'a str, Box<Expr<'a>>),
    Let(&'a str, Box<Expr<'a>>, Box<Expr<'a>>),
    Int(usize),
    Bool(bool),
    Tuple(Vec<Expr<'a>>),
}

impl Display for Expr<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Var(v) => write!(f, "{v}"),
            Expr::App(e1, e2) => match (e1.as_ref(), e2.as_ref()) {
                (Expr::Abs(_, _), _) => write!(f, "({e1}) {e2}"),
                (_, Expr::App(_, _)) => write!(f, "{e1} ({e2})"),
                (_, Expr::Abs(_, _)) => write!(f, "{e1} ({e2})"),
                _ => write!(f, "{e1} {e2}"),
            },
            Expr::Abs(v, e) => write!(f, "λ{v}.{e}"),
            Expr::Let(v, e1, e2) => write!(f, "let {v} = {e1} in {e2}"),
            Expr::Int(n) => write!(f, "{n}"),
            Expr::Bool(b) => write!(f, "{b}"),
            Expr::Tuple(es) => {
                let es = es
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "({es})")
            }
        }
    }
}
