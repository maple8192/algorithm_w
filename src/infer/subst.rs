use std::{collections::HashMap, fmt::Display};

use indexing_fmt::FormatSubscript;

use crate::infer::r#type::Type;

#[derive(Debug, Default)]
pub struct Subst {
    pub map: HashMap<usize, Type>,
}

impl Display for Subst {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.map.is_empty() {
            write!(f, "{{}}")
        } else {
            let ss = self
                .map
                .iter()
                .map(|(v, t)| format!("{t}/t{}", v.to_subscript()))
                .collect::<Vec<_>>()
                .join(", ");
            write!(f, "{{{ss}}}")
        }
    }
}

impl Subst {
    pub fn compose(&self, subst: &Subst) -> Subst {
        Subst {
            map: subst
                .map
                .clone()
                .into_iter()
                .chain(self.map.iter().map(|(&v, t)| (v, t.apply(subst))))
                .collect(),
        }
    }
}
