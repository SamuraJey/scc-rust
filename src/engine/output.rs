use std::fs;
use std::time::Instant;

use crate::format;
use crate::model::FileStats;

use super::config::RunConfig;
use super::diagnostics::sql_timestamp_utc;

pub(super) fn write_output(rendered: &str, output: Option<&str>) -> Result<(), String> {
    if let Some(path) = output {
        let _ = fs::write(path, rendered);
        println!("results written to {path}");
        Ok(())
    } else {
        print!("{rendered}");
        Ok(())
    }
}

pub(super) fn write_format_multi(
    spec: &str,
    stats: &[FileStats],
    config: &RunConfig,
    run_start: Instant,
) -> Result<(), String> {
    let mut stdout = String::new();
    for item in spec.split(',') {
        let Some((fmt_raw, target)) = split_format_multi_item(item) else {
            continue;
        };
        let fmt = fmt_raw.to_ascii_lowercase();
        if fmt == "csv-stream" {
            let rendered = format::render(
                stats,
                &fmt,
                &config.sort_by,
                render_options(config, run_start.elapsed().as_secs_f64()),
            )?;
            print!("{rendered}");
            continue;
        }

        let rendered = if format::FORMATS.contains(&fmt.as_str()) {
            format::render(
                stats,
                &fmt,
                &config.sort_by,
                render_options(config, run_start.elapsed().as_secs_f64()),
            )?
        } else {
            String::new()
        };

        if target == "stdout" {
            stdout.push_str(&rendered);
            stdout.push('\n');
        } else if let Err(err) = fs::write(target, rendered) {
            print!("{target} unable to be written to for format {fmt_raw}: {err}");
        }
    }
    print!("{stdout}");
    Ok(())
}

fn split_format_multi_item(item: &str) -> Option<(&str, &str)> {
    let mut parts = item.split(':');
    let fmt = parts.next()?;
    let target = parts.next()?;
    parts.next().is_none().then_some((fmt, target))
}

pub(super) fn render_options(config: &RunConfig, elapsed_seconds: f64) -> format::RenderOptions {
    let sql_project = config
        .sql_project
        .clone()
        .filter(|project| !project.is_empty())
        .or_else(|| Some(config.paths.join(",")));
    format::RenderOptions {
        by_file: config.by_file,
        character: config.character,
        percent: config.percent,
        no_cocomo: config.no_cocomo,
        sloccount_format: config.sloccount_format,
        avg_wage: config.avg_wage,
        overhead: config.overhead,
        eaf: config.eaf,
        cocomo_project_type: config.cocomo_project_type.clone(),
        currency_symbol: config.currency_symbol.clone(),
        no_size: config.no_size,
        size_unit: config.size_unit.clone(),
        no_hborder: config.no_hborder,
        ci: config.ci,
        sql_project,
        elapsed_seconds,
        timestamp: sql_timestamp_utc(),
        locomo: config.locomo,
        locomo_preset: config.locomo_preset.clone(),
        locomo_review: config.locomo_review,
        locomo_config: config.locomo_config.clone(),
        locomo_input_price: config.locomo_input_price,
        locomo_output_price: config.locomo_output_price,
        locomo_tps: config.locomo_tps,
        locomo_cycles: config.locomo_cycles,
    }
}
