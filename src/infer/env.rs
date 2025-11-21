use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
};

use crate::infer::{scheme::Scheme, subst::Subst};

#[derive(Debug, Clone, Default)]
pub struct Env {
    pub map: HashMap<String, Scheme>,
}

impl Display for Env {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.map.is_empty() {
            write!(f, "{{}}")
        } else {
            let es = self
                .map
                .iter()
                .map(|(v, s)| format!("{v}: {s}"))
                .collect::<Vec<_>>()
                .join(", ");
            write!(f, "{{{es}}}")
        }
    }
}

impl Env {
    pub fn apply(&self, subst: &Subst) -> Env {
        Env {
            map: self
                .map
                .iter()
                .map(|(v, s)| (v.clone(), s.apply(subst)))
                .collect(),
        }
    }

    pub fn free_vars(&self) -> HashSet<usize> {
        self.map.values().fold(HashSet::new(), |fv, s| {
            fv.union(&s.free_vars()).copied().collect()
        })
    }
}
