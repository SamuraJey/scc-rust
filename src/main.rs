mod cli;
#[path = "count/mod.rs"]
mod count;
mod engine;
#[path = "format/mod.rs"]
mod format;
#[path = "language/mod.rs"]
mod language;
mod mcp;
mod model;

fn main() {
    let argv = std::env::args().collect::<Vec<_>>();
    if argv.iter().skip(1).any(|arg| arg == "--mcp") {
        std::process::exit(mcp::serve(env!("CARGO_PKG_VERSION")));
    }
    std::process::exit(cli::run(argv));
}
