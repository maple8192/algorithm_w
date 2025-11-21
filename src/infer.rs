use std::{
    collections::{HashMap, HashSet},
    iter::once,
};

use crate::{
    expr::Expr,
    infer::{
        env::Env, error::InferError, scheme::Scheme, subst::Subst, tree::InferTree, r#type::Type,
    },
};

mod env;
mod error;
mod scheme;
mod subst;
mod tree;
mod r#type;

type InferResult = Result<(Subst, Type, InferTree), InferError>;
type UnifyResult = Result<(Subst, InferTree), InferError>;

pub fn infer(expr: &Expr) -> Result<(Type, InferTree), InferError> {
    let env = Env::default();
    let (_, ty, tree) = Inference::default().infer(&env, expr)?;
    Ok((ty, tree))
}

#[derive(Debug, Default)]
struct Inference {
    counter: usize,
}

impl Inference {
    pub fn infer(&mut self, env: &Env, expr: &Expr) -> InferResult {
        match expr {
            Expr::Var(v) => self.infer_var(env, expr, v),
            Expr::App(e1, e2) => self.infer_app(env, expr, e1, e2),
            Expr::Abs(v, e) => self.infer_abs(env, expr, v, e),
            Expr::Let(v, e1, e2) => self.infer_let(env, expr, v, e1, e2),
            Expr::Int(_) => self.infer_int(env, expr),
            Expr::Bool(_) => self.infer_bool(env, expr),
            Expr::Tuple(es) => self.infer_tuple(env, expr, es),
        }
    }

    #[cfg_attr(doc, katexit::katexit)]
    /// $$
    /// \frac{x : \sigma \in \Gamma \qquad \tau = \mathrm{inst}(\sigma)}{\Gamma \vdash x : \tau} \ (\text{T-Var})
    /// $$
    fn infer_var(&mut self, env: &Env, expr: &Expr, v: &str) -> InferResult {
        let input = format!("{env} ⊢ {expr} ⇒");
        let Some(scheme) = env.map.get(v) else {
            return Err(InferError::UnboundVariable(v.to_string()));
        };
        let inst = self.instantiate(scheme);
        let tree = InferTree::new("T-Var", &input, &inst.to_string(), vec![]);
        Ok((Subst::default(), inst, tree))
    }

    #[cfg_attr(doc, katexit::katexit)]
    /// $$
    /// \frac{\Gamma \vdash e_1 : \tau_1 \qquad \Gamma \vdash e_2 : \tau_2 \qquad \alpha \ \mathrm{fresh} \qquad S = \mathrm{unify}(\tau_1, \\, \tau_2 \to \alpha)}{\Gamma \vdash e_1 e_2 : S(\alpha)} \ (\text{T-App})
    /// $$
    fn infer_app(&mut self, env: &Env, expr: &Expr, e1: &Expr, e2: &Expr) -> InferResult {
        let input = format!("{env} ⊢ {expr} ⇒");
        let res = self.gen_type_var();
        let (s1, t1, tree1) = self.infer(env, e1)?;
        let (s2, t2, tree2) = self.infer(&env.apply(&s1), e2)?;
        let (s3, tree3) = self.unify(
            &t1.apply(&s2),
            &Type::Arrow(Box::new(t2), Box::new(res.clone())),
        )?;
        let subst = s1.compose(&s2).compose(&s3);
        let res = res.apply(&s3);
        let tree = InferTree::new("T-App", &input, &res.to_string(), vec![tree1, tree2, tree3]);
        Ok((subst, res, tree))
    }

    #[cfg_attr(doc, katexit::katexit)]
    /// $$
    /// \frac{\Gamma, \\, x : \alpha \vdash e : \tau \qquad \alpha \ \mathrm{fresh}}{\Gamma \vdash \lambda x. e : \alpha \to \tau} \ (\text{T-Lam})
    /// $$
    fn infer_abs(&mut self, env: &Env, expr: &Expr, v: &str, e: &Expr) -> InferResult {
        let input = format!("{env} ⊢ {expr} ⇒");
        let t1 = self.gen_type_var();
        let env = Env {
            map: env
                .map
                .clone()
                .into_iter()
                .chain(once((
                    v.to_string(),
                    Scheme {
                        vars: HashSet::default(),
                        ty: t1.clone(),
                    },
                )))
                .collect(),
        };
        let (s1, t2, tree1) = self.infer(&env, e)?;
        let res = Type::Arrow(Box::new(t1.apply(&s1)), Box::new(t2));
        let tree = InferTree::new("T-Lam", &input, &res.to_string(), vec![tree1]);
        Ok((s1, res, tree))
    }

    #[cfg_attr(doc, katexit::katexit)]
    /// $$
    /// \frac{\Gamma \vdash e_1 : \tau_1 \qquad \sigma = \mathrm{gen}(\Gamma, \\, \tau_1) \qquad \Gamma, \\, x : \sigma \vdash e_2 : \tau_2}{\Gamma \vdash \text{let} \ x = e_1 \ \text{in} \ e_2 : \tau_2} \ (\text{T-Let})
    /// $$
    fn infer_let(&mut self, env: &Env, expr: &Expr, v: &str, e1: &Expr, e2: &Expr) -> InferResult {
        let input = format!("{env} ⊢ {expr} ⇒");
        let (s1, t1, tree1) = self.infer(env, e1)?;
        let env = env.apply(&s1);
        let general = t1.generalize(&env);
        let env = Env {
            map: env
                .map
                .clone()
                .into_iter()
                .chain(once((v.to_string(), general)))
                .collect(),
        };
        let (s2, t2, tree2) = self.infer(&env, e2)?;
        let subst = s1.compose(&s2);
        let tree = InferTree::new("T-Let", &input, &t2.to_string(), vec![tree1, tree2]);
        Ok((subst, t2, tree))
    }

    #[cfg_attr(doc, katexit::katexit)]
    /// $$
    /// \frac{}{\Gamma \vdash n : \mathrm{Int}} \ (\text{T-Int})
    /// $$
    fn infer_int(&mut self, env: &Env, expr: &Expr) -> InferResult {
        let input = format!("{env} ⊢ {expr} ⇒");
        let tree = InferTree::new("T-Int", &input, "Int", vec![]);
        Ok((Subst::default(), Type::Int, tree))
    }

    #[cfg_attr(doc, katexit::katexit)]
    /// $$
    /// \frac{}{\Gamma \vdash b : \mathrm{Bool}} \ (\text{T-Bool})
    /// $$
    fn infer_bool(&mut self, env: &Env, expr: &Expr) -> InferResult {
        let input = format!("{env} ⊢ {expr} ⇒");
        let tree = InferTree::new("T-Bool", &input, "Bool", vec![]);
        Ok((Subst::default(), Type::Bool, tree))
    }

    #[cfg_attr(doc, katexit::katexit)]
    /// $$
    /// \frac{\Gamma \vdash e_1 : \tau_1 \qquad \Gamma \vdash e_2 : \tau_2}{\Gamma \vdash (e_1, \\, e_2) : (\tau_1, \\, \tau_2)} \ (\text{T-Tuple})
    /// $$
    fn infer_tuple(&mut self, env: &Env, expr: &Expr, es: &[Expr]) -> InferResult {
        let input = format!("{env} ⊢ {expr} ⇒");
        let (subst, ts, trees, _) = es.iter().try_fold(
            (Subst::default(), vec![], vec![], env.clone()),
            |(subst, ts, trees, env), e| {
                let (s, t, tr) = self.infer(&env, e)?;
                let subst = subst.compose(&s);
                let ts = [ts, vec![t]].concat();
                let trees = [trees, vec![tr]].concat();
                let env = env.apply(&s);
                Ok((subst, ts, trees, env))
            },
        )?;
        let res = Type::Tuple(ts);
        let tree = InferTree::new("T-Tuple", &input, &res.to_string(), trees);
        Ok((subst, res, tree))
    }

    fn unify(&self, t1: &Type, t2: &Type) -> UnifyResult {
        match (t1, t2) {
            (Type::Var(v), ty) | (ty, Type::Var(v)) if ty == &Type::Var(*v) => {
                self.unify_refl(t1, t2)
            }
            (Type::Var(v), ty) | (ty, Type::Var(v)) if ty.occurs_check(*v) => {
                Err(InferError::OccursCheck(*v, ty.clone()))
            }
            (Type::Var(v), ty) | (ty, Type::Var(v)) => self.unify_var(t1, t2, *v, ty),
            (Type::Arrow(a1, a2), Type::Arrow(b1, b2)) => self.unify_arrow(t1, t2, a1, a2, b1, b2),
            (Type::Int, Type::Int) => self.unify_int(t1, t2),
            (Type::Bool, Type::Bool) => self.unify_bool(t1, t2),
            (Type::Tuple(ts1), Type::Tuple(ts2)) if ts1.len() == ts2.len() => {
                self.unify_tuple(t1, t2, ts1, ts2)
            }
            _ => Err(InferError::UnificationFailure(t1.clone(), t2.clone())),
        }
    }

    #[cfg_attr(doc, katexit::katexit)]
    /// $$
    /// \frac{}{\mathrm{unify}(\tau, \\, \tau) = \emptyset} \ (\text{U-Refl})
    /// $$
    fn unify_refl(&self, t1: &Type, t2: &Type) -> UnifyResult {
        let input = format!("{t1} ~ {t2}");
        let tree = InferTree::new("U-Refl", &input, "{}", vec![]);
        Ok((Subst::default(), tree))
    }

    #[cfg_attr(doc, katexit::katexit)]
    /// $$
    /// \frac{\alpha \not \in \mathrm{ftv}(\tau)}{\mathrm{unify}(\alpha, \\, \tau) = [\alpha \mapsto \tau]} \ (\text{U-VarL}) \qquad \frac{\alpha \not \in \mathrm{ftv}(\tau)}{\mathrm{unify}(\tau, \\, \alpha) = [\alpha \mapsto \tau]} \ (\text{U-VarR})
    /// $$
    fn unify_var(&self, t1: &Type, t2: &Type, v: usize, ty: &Type) -> UnifyResult {
        let input = format!("{t1} ~ {t2}");
        let subst = Subst {
            map: HashMap::from([(v, ty.clone())]),
        };
        let tree = InferTree::new("U-Var", &input, &subst.to_string(), vec![]);
        Ok((subst, tree))
    }

    #[cfg_attr(doc, katexit::katexit)]
    /// $$
    /// \frac{S_1 = \mathrm{unify}(\tau_1, \\, \tau_3) \qquad S_2 = \mathrm{unify}(S_1(\tau_2), \\, S_1(\tau_4))}{\mathrm{unify}(\tau_1 \to \tau_2, \\, \tau_3 \to \tau_4) = S_2 \circ S_1} \ (\text{U-Arrow})
    /// $$
    fn unify_arrow(
        &self,
        t1: &Type,
        t2: &Type,
        a1: &Type,
        a2: &Type,
        b1: &Type,
        b2: &Type,
    ) -> UnifyResult {
        let input = format!("{t1} ~ {t2}");
        let (s1, tree1) = self.unify(a1, b1)?;
        let (s2, tree2) = self.unify(&a2.apply(&s1), &b2.apply(&s1))?;
        let subst = s1.compose(&s2);
        let tree = InferTree::new("U-Arrow", &input, &subst.to_string(), vec![tree1, tree2]);
        Ok((subst, tree))
    }

    #[cfg_attr(doc, katexit::katexit)]
    /// $$
    /// \frac{}{\mathrm{unify}(\mathrm{Int}, \\, \mathrm{Int}) = \emptyset} \ (\text{U-Int})
    /// $$
    fn unify_int(&self, t1: &Type, t2: &Type) -> UnifyResult {
        let input = format!("{t1} ~ {t2}");
        let tree = InferTree::new("U-Int", &input, "{}", vec![]);
        Ok((Subst::default(), tree))
    }

    #[cfg_attr(doc, katexit::katexit)]
    /// $$
    /// \frac{}{\mathrm{unify}(\mathrm{Bool}, \\, \mathrm{Bool}) = \emptyset} \ (\text{U-Bool})
    /// $$
    fn unify_bool(&self, t1: &Type, t2: &Type) -> UnifyResult {
        let input = format!("{t1} ~ {t2}");
        let tree = InferTree::new("U-Bool", &input, "{}", vec![]);
        Ok((Subst::default(), tree))
    }

    #[cfg_attr(doc, katexit::katexit)]
    /// $$
    /// \frac{S_1 = \mathrm{unify}(\tau_1, \\, \tau_3) \qquad S_2 = \mathrm{unify}(S_1(\tau_2), \\, S_1(\tau_4))}{\mathrm{unify}((\tau_1, \\, \tau_2), \\, (\tau_3, \\, \tau_4)) = S_2 \circ S_1} \ (\text{U-Tuple})
    /// $$
    fn unify_tuple(&self, t1: &Type, t2: &Type, ts1: &[Type], ts2: &[Type]) -> UnifyResult {
        let input = format!("{t1} ~ {t2}");
        let (subst, trees) = ts1.iter().zip(ts2).try_fold(
            (Subst::default(), vec![]),
            |(subst, trees), (t1, t2)| {
                let (s, t) = self.unify(&t1.apply(&subst), &t2.apply(&subst))?;
                let subst = subst.compose(&s);
                let trees = [trees, vec![t]].concat();
                Ok((subst, trees))
            },
        )?;
        let tree = InferTree::new("U-Tuple", &input, &subst.to_string(), trees);
        Ok((subst, tree))
    }

    fn instantiate(&mut self, scheme: &Scheme) -> Type {
        let subst = Subst {
            map: scheme
                .vars
                .iter()
                .map(|&v| (v, self.gen_type_var()))
                .collect(),
        };
        scheme.ty.apply(&subst)
    }

    fn gen_type_var(&mut self) -> Type {
        let var = Type::Var(self.counter);
        self.counter += 1;
        var
    }
}
