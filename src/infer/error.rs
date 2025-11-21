use indexing_fmt::FormatSubscript;
use thiserror::Error;

use crate::infer::r#type::Type;

#[derive(Debug, Error)]
pub enum InferError {
    #[error("Variable '{0}' not found in environment")]
    UnboundVariable(String),

    #[error("Cannot unify types: expected {0}, found {1}")]
    UnificationFailure(Type, Type),

    #[error("Occurs check failed: variable 't{v}' occurs in type {1}", v=.0.to_subscript())]
    OccursCheck(usize, Type),
}
