use std::convert::identity;

use chumsky::{Parser, error::Rich, input::Input, input::Stream};
use logos::Logos;

use crate::{expr::Expr, parser::expr::expr, token::Token};

mod expr;
mod term;

pub fn parse(src: &str) -> Result<Expr<'_>, Vec<Rich<'_, Token<'_>>>> {
    let token_iter = Token::lexer(src).spanned().map(|(tok, span)| match tok {
        Ok(tok) => (tok, span.into()),
        Err(()) => (Token::Error, span.into()),
    });
    let token_stream = Stream::from_iter(token_iter).map((0..src.len()).into(), identity);
    expr().parse(token_stream).into_result()
}
