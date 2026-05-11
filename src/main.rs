mod cli;
#[path = "count/mod.rs"]
mod count;
mod engine;
#[path = "format/mod.rs"]
mod format;
#[path = "language/mod.rs"]
mod language;
mod model;

fn main() {
    std::process::exit(cli::run(std::env::args().collect()));
}
