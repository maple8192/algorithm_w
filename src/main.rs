use std::{env::args, io::stdin};

use ariadne::{Color, Config, IndexType, Label, Report, ReportKind, Source};

use crate::{infer::infer, parser::parse};

mod expr;
mod infer;
mod parser;
mod token;

fn main() {
    let args = args().skip(1).collect::<Vec<_>>();

    let srcs: Box<dyn Iterator<Item = String>> = if !args.is_empty() {
        Box::new(args.into_iter())
    } else {
        Box::new(
            stdin()
                .lines()
                .map_while(|s| s.ok())
                .take_while(|s| s != ":q"),
        )
    };

    for src in srcs {
        let expr = match parse(&src) {
            Ok(expr) => expr,
            Err(errs) => {
                for err in errs {
                    Report::build(ReportKind::Error, ((), err.span().into_range()))
                        .with_config(Config::new().with_index_type(IndexType::Byte))
                        .with_code(3)
                        .with_message(err.to_string())
                        .with_label(
                            Label::new(((), err.span().into_range()))
                                .with_message(err.reason().to_string())
                                .with_color(Color::Red),
                        )
                        .finish()
                        .eprint(Source::from(&src))
                        .unwrap();
                }
                continue;
            }
        };

        let (ty, tree) = match infer(&expr) {
            Ok(r) => r,
            Err(err) => {
                eprintln!("{err}");
                continue;
            }
        };

        println!("{expr} : {ty}");
        println!("{tree}");
    }
}
