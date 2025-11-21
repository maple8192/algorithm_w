use std::{collections::HashSet, fmt::Display};

use indexing_fmt::FormatSubscript;

use crate::infer::{env::Env, scheme::Scheme, subst::Subst};

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Var(usize),
    Arrow(Box<Type>, Box<Type>),
    Int,
    Bool,
    Tuple(Vec<Type>),
}

impl Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Type::Var(i) => write!(f, "t{}", i.to_subscript()),
            Type::Arrow(t1, t2) => match t1.as_ref() {
                Type::Arrow(_, _) => write!(f, "({t1}) → {t2}"),
                _ => write!(f, "{t1} → {t2}"),
            },
            Type::Int => write!(f, "Int"),
            Type::Bool => write!(f, "Bool"),
            Type::Tuple(ts) => {
                let ts = ts
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "{ts}")
            }
        }
    }
}

impl Type {
    pub fn apply(&self, subst: &Subst) -> Type {
        match self {
            Type::Var(i) => subst.map.get(i).cloned().unwrap_or_else(|| self.clone()),
            Type::Arrow(t1, t2) => {
                Type::Arrow(Box::new(t1.apply(subst)), Box::new(t2.apply(subst)))
            }
            Type::Int => Type::Int,
            Type::Bool => Type::Bool,
            Type::Tuple(ts) => Type::Tuple(ts.iter().map(|t| t.apply(subst)).collect()),
        }
    }

    pub fn free_vars(&self) -> HashSet<usize> {
        match self {
            Type::Var(v) => HashSet::from([*v]),
            Type::Arrow(t1, t2) => t1.free_vars().union(&t2.free_vars()).copied().collect(),
            Type::Int => HashSet::new(),
            Type::Bool => HashSet::new(),
            Type::Tuple(ts) => ts.iter().fold(HashSet::new(), |fv, t| {
                fv.union(&t.free_vars()).copied().collect()
            }),
        }
    }

    pub fn generalize(&self, env: &Env) -> Scheme {
        let type_free_vars = self.free_vars();
        let env_free_vars = env.free_vars();
        let free_vars = type_free_vars.difference(&env_free_vars).copied().collect();
        Scheme {
            vars: free_vars,
            ty: self.clone(),
        }
    }

    pub fn occurs_check(&self, v: usize) -> bool {
        match self {
            Type::Var(i) => v == *i,
            Type::Arrow(t1, t2) => t1.occurs_check(v) || t2.occurs_check(v),
            Type::Int => false,
            Type::Bool => false,
            Type::Tuple(ts) => ts.iter().any(|t| t.occurs_check(v)),
        }
    }
}
