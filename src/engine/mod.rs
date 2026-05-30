mod config;
mod diagnostics;
mod ignore;
mod output;
mod processor;
mod walker;

use std::time::Instant;

use crate::format;
use crate::language;

use config::parse_config;
use diagnostics::{debug_log, emit_startup_diagnostics};
use output::{render_options, write_format_multi, write_output};
use processor::{needs_file_paths, process_candidates, remove_duplicate_files};
use walker::collect_all_paths;

pub(crate) struct Analysis {
    pub(crate) stats: Vec<crate::model::FileStats>,
    pub(crate) sort_by: String,
    pub(crate) options: format::RenderOptions,
}

pub fn run(args: &[String]) -> Result<(), String> {
    let run_start = Instant::now();
    let config = parse_config(args)?;
    emit_startup_diagnostics(&config);
    if config.languages {
        print!("{}", language::render_languages());
        return Ok(());
    }
    let analysis = analyze_config(&config, run_start)?;
    if let Some(spec) = &config.format_multi {
        if !spec.is_empty() {
            write_format_multi(spec, &analysis.stats, &config, run_start)?;
            return Ok(());
        }
    }
    let format_start = Instant::now();
    let rendered = format::render(
        &analysis.stats,
        &config.format,
        &analysis.sort_by,
        analysis.options,
    )?;
    if config.debug {
        debug_log(format!(
            "milliseconds to build formatted string: {}",
            format_start.elapsed().as_millis()
        ));
    }
    write_output(&rendered, config.output.as_deref())
}

pub(crate) fn analyze(args: &[String]) -> Result<Analysis, String> {
    let run_start = Instant::now();
    let config = parse_config(args)?;
    analyze_config(&config, run_start)
}

fn analyze_config(config: &config::RunConfig, run_start: Instant) -> Result<Analysis, String> {
    let candidates = collect_all_paths(config)?;
    let read_start = Instant::now();
    let mut stats = process_candidates(candidates, config)?;
    if config.debug {
        debug_log(format!(
            "milliseconds reading files into memory: {}",
            read_start.elapsed().as_millis()
        ));
    }
    if config.no_duplicates {
        remove_duplicate_files(&mut stats);
    }
    if needs_file_paths(config) {
        stats.sort_by(|a, b| a.language.cmp(&b.language).then(a.path.cmp(&b.path)));
    }
    Ok(Analysis {
        stats,
        sort_by: config.sort_by.clone(),
        options: render_options(config, run_start.elapsed().as_secs_f64()),
    })
}
