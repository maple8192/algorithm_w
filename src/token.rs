use std::fmt::Display;

use logos::Logos;

#[derive(Debug, Logos, Clone, PartialEq)]
#[logos(skip r"\pZ+")]
pub enum Token<'a> {
    #[token("\\")]
    Lambda,
    #[token("->")]
    Arrow,
    #[token("=")]
    Eq,
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token(",")]
    Comma,

    #[token("let")]
    Let,
    #[token("in")]
    In,
    #[token("true")]
    True,
    #[token("false")]
    False,

    #[regex(r"[0-9]+")]
    Int(&'a str),
    #[regex(r"[\pL_][\pL\pN_]*")]
    Ident(&'a str),

    Error,
}

impl Display for Token<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Lambda => write!(f, "\\"),
            Token::Arrow => write!(f, "->"),
            Token::Eq => write!(f, "="),
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::Comma => write!(f, ","),
            Token::Let => write!(f, "let"),
            Token::In => write!(f, "in"),
            Token::True => write!(f, "true"),
            Token::False => write!(f, "false"),
            Token::Int(n) => write!(f, "{n}"),
            Token::Ident(s) => write!(f, "{s}"),
            Token::Error => write!(f, "<error>"),
        }
    }
}
