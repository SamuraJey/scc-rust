mod cli;
mod count;
mod format;
mod language;

fn main() {
    let code = cli::run(std::env::args().collect());
    if code != 0 {
        std::process::exit(code);
    }
}
