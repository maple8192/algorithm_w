use std::{collections::HashSet, fmt::Display};

use indexing_fmt::FormatSubscript;

use crate::infer::{subst::Subst, r#type::Type};

#[derive(Debug, Clone)]
pub struct Scheme {
    pub vars: HashSet<usize>,
    pub ty: Type,
}

impl Display for Scheme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.vars.is_empty() {
            write!(f, "{}", self.ty)
        } else {
            let vs = self
                .vars
                .iter()
                .map(|v| format!("t{}", v.to_subscript()))
                .collect::<Vec<_>>()
                .join(" ");
            write!(f, "∀{vs}. {}", self.ty)
        }
    }
}

impl Scheme {
    pub fn apply(&self, subst: &Subst) -> Scheme {
        let subst = Subst {
            map: subst
                .map
                .clone()
                .into_iter()
                .filter(|(v, _)| !self.vars.contains(v))
                .collect(),
        };
        Scheme {
            vars: self.vars.clone(),
            ty: self.ty.apply(&subst),
        }
    }

    pub fn free_vars(&self) -> HashSet<usize> {
        self.ty
            .free_vars()
            .difference(&self.vars)
            .copied()
            .collect()
    }
}
