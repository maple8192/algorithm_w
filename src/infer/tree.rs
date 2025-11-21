use std::fmt::Display;

#[derive(Debug, Clone)]
pub struct InferTree {
    rule: String,
    input: String,
    output: String,
    children: Vec<InferTree>,
}

impl Display for InferTree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.fmt_with_indent(f, 0)
    }
}

impl InferTree {
    pub fn new(rule: &str, input: &str, output: &str, children: Vec<InferTree>) -> Self {
        Self {
            rule: rule.to_string(),
            input: input.to_string(),
            output: output.to_string(),
            children,
        }
    }

    fn fmt_with_indent(&self, f: &mut std::fmt::Formatter<'_>, n: usize) -> std::fmt::Result {
        write!(f, "{}", "  ".repeat(n))?;
        writeln!(f, "{}: {} => {}", self.rule, self.input, self.output)?;
        for child in &self.children {
            child.fmt_with_indent(f, n + 1)?;
        }
        Ok(())
    }
}
