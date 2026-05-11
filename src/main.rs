#![allow(dead_code)]
mod cli;
mod config;
mod count;
mod error;
mod exit;
mod format;
mod language;
mod model;
mod output;
mod walk;

use crate::exit::ExitCode;

fn main() {
    let code = match cli::run(std::env::args().collect()) {
        Ok(()) => ExitCode::Success,
        Err(err) => {
            err.emit();
            err.code
        }
    };
    std::process::exit(code as i32);
}
