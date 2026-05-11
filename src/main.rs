mod cli;
mod count;
mod engine;
mod format;
mod language;
mod model;

fn main() {
    std::process::exit(cli::run(std::env::args().collect()));
}
