//! `bower-follow`: see the crate docs.

use std::process::ExitCode;

use bower_follow::{Follow, ProcessRunner, ShellGit, Verb};

fn main() -> ExitCode {
    let verb = match Verb::parse(std::env::args().skip(1)) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("bower-follow: {e}");
            return ExitCode::from(2);
        }
    };
    match verb {
        Verb::Help => {
            println!("{}", Verb::USAGE);
            ExitCode::SUCCESS
        }
        Verb::Version => {
            println!("bower-follow {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        verb => match Follow::new(ShellGit::at("."), ProcessRunner { echo: true }).run(&verb) {
            Ok(report) => {
                print!("{}", report.text);
                ExitCode::from(report.code)
            }
            Err(e) => {
                eprintln!("bower-follow: {e}");
                ExitCode::from(2)
            }
        },
    }
}
