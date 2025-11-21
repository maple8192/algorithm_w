use chumsky::{
    IterParser, Parser,
    error::Rich,
    extra,
    input::ValueInput,
    prelude::{choice, just},
    select,
    span::SimpleSpan,
};

use crate::{expr::Expr, token::Token};

pub fn term<'a, 'b: 'a, I>(
    expr: impl Parser<'a, I, Expr<'b>, extra::Err<Rich<'a, Token<'b>>>> + Clone,
) -> impl Parser<'a, I, Expr<'b>, extra::Err<Rich<'a, Token<'b>>>> + Clone
where
    I: ValueInput<'a, Token = Token<'b>, Span = SimpleSpan>,
{
    // variable: <ident>
    let var = select! { Token::Ident(v) => Expr::Var(v) };

    // integer literal: <int>
    let int = select! { Token::Int(n) => n }
        .try_map(|n, span| n.parse().map_err(|e| Rich::custom(span, e)))
        .map(Expr::Int);

    // boolean literal: "true" | "false"
    let bool = select! { Token::True => true, Token::False => false }.map(Expr::Bool);

    // parenthesis: "(" <expr> ")"
    let paren = expr
        .clone()
        .delimited_by(just(Token::LParen), just(Token::RParen));

    // tuple: "(" <expr> "," <expr> { "," <expr> } ")"
    let tuple = expr
        .separated_by(just(Token::Comma))
        .at_least(2)
        .collect()
        .delimited_by(just(Token::LParen), just(Token::RParen))
        .map(Expr::Tuple);

    choice((var, int, bool, paren, tuple))
}
