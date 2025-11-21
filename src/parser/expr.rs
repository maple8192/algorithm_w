use chumsky::{
    Parser,
    error::Rich,
    extra,
    input::ValueInput,
    prelude::{choice, just, recursive},
    select,
    span::SimpleSpan,
};

use crate::{expr::Expr, parser::term::term, token::Token};

pub fn expr<'a, 'b: 'a, I>() -> impl Parser<'a, I, Expr<'b>, extra::Err<Rich<'a, Token<'b>>>>
where
    I: ValueInput<'a, Token = Token<'b>, Span = SimpleSpan>,
{
    recursive(|expr| {
        // let binding: "let" <ident> "=" <expr> "in" <expr>
        let lete = just(Token::Let)
            .ignore_then(select! { Token::Ident(v) => v })
            .then_ignore(just(Token::Eq))
            .then(expr.clone())
            .then_ignore(just(Token::In))
            .then(expr.clone())
            .map(|((v, e1), e2)| Expr::Let(v, Box::new(e1), Box::new(e2)));

        // abstraction: "\" <ident> "->" <expr>
        let abs = just(Token::Lambda)
            .ignore_then(select! {Token::Ident(v) => v})
            .then_ignore(just(Token::Arrow))
            .then(expr.clone())
            .map(|(v, e)| Expr::Abs(v, Box::new(e)));

        // application: <expr> <expr>
        let app = term(expr.clone()).foldl(term(expr).repeated(), |e1, e2| {
            Expr::App(Box::new(e1), Box::new(e2))
        });

        choice((lete, abs, app))
    })
}
