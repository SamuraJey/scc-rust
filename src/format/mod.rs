use std::collections::BTreeMap;
use std::env;
use std::fmt::Write as _;

use crate::model::FileStats;

pub const FORMATS: &[&str] = &[
    "tabular",
    "wide",
    "json",
    "json2",
    "csv",
    "csv-stream",
    "cloc-yaml",
    "cloc-yml",
    "html",
    "html-table",
    "sql",
    "sql-insert",
    "openmetrics",
];

#[derive(Debug, Clone, Default)]
struct Total {
    language: String,
    files: usize,
    lines: usize,
    blanks: usize,
    comments: usize,
    code: usize,
    complexity: usize,
    weighted_complexity: f64,
    bytes: usize,
    uloc: usize,
    max_line_length: usize,
    line_length_sum: usize,
    line_length_count: usize,
    generated: usize,
    minified: usize,
}

#[derive(Debug, Clone, Default)]
pub struct RenderOptions {
    pub by_file: bool,
    pub character: bool,
    pub percent: bool,
    pub no_cocomo: bool,
    pub sloccount_format: bool,
    pub avg_wage: i64,
    pub overhead: f64,
    pub eaf: f64,
    pub cocomo_project_type: String,
    pub currency_symbol: String,
    pub no_size: bool,
    pub size_unit: String,
    pub no_hborder: bool,
    pub ci: bool,
    pub sql_project: Option<String>,
    pub elapsed_seconds: f64,
    pub timestamp: String,
    pub locomo: bool,
    pub locomo_preset: String,
    pub locomo_review: f64,
    pub locomo_config: String,
    pub locomo_input_price: Option<f64>,
    pub locomo_output_price: Option<f64>,
    pub locomo_tps: Option<f64>,
    pub locomo_cycles: Option<f64>,
}

pub fn render(
    files: &[FileStats],
    format: &str,
    sort_by: &str,
    options: RenderOptions,
) -> Result<String, String> {
    match format {
        "tabular" | "wide" => Ok(render_tabular(files, format == "wide", sort_by, options)),
        "json" => Ok(render_json(files, options.by_file, sort_by)),
        "json2" => Ok(render_json2(files, options.by_file, sort_by, &options)),
        "csv" => Ok(render_csv(files, options.by_file, sort_by)),
        "csv-stream" => Ok(render_csv_stream(files, sort_by)),
        "cloc-yaml" | "cloc-yml" => Ok(render_yaml(files, options.elapsed_seconds)),
        "html" => Ok(render_html(
            files,
            options.by_file,
            sort_by,
            false,
            &options,
        )),
        "html-table" => Ok(render_html(files, options.by_file, sort_by, true, &options)),
        "sql" => Ok(render_sql(
            files,
            sort_by,
            true,
            options.sql_project.as_deref(),
            &options,
        )),
        "sql-insert" => Ok(render_sql(
            files,
            sort_by,
            false,
            options.sql_project.as_deref(),
            &options,
        )),
        "openmetrics" => Ok(render_openmetrics(files, options.by_file, sort_by)),
        _ => Ok(render_tabular(files, false, sort_by, options)),
    }
}

fn totals(files: &[FileStats], sort_by: &str) -> Vec<Total> {
    let mut map: BTreeMap<String, Total> = BTreeMap::new();
    for f in files {
        let language = display_language(f);
        let t = map.entry(language.clone()).or_insert_with(|| Total {
            language,
            ..Total::default()
        });
        t.files += 1;
        t.lines += f.lines;
        t.blanks += f.blanks;
        t.comments += f.comments;
        t.code += f.code;
        t.complexity += f.complexity;
        t.weighted_complexity += complexity_weight(f.complexity, f.code);
        t.bytes += f.bytes;
        t.uloc += f.uloc;
        t.max_line_length = t.max_line_length.max(f.max_line_length);
        t.line_length_sum += f.line_length_sum;
        t.line_length_count += f.line_length_count;
        t.generated += usize::from(f.generated);
        t.minified += usize::from(f.minified);
    }
    let mut totals = map.into_values().collect::<Vec<_>>();
    sort_totals(&mut totals, sort_by);
    totals
}

fn render_tabular(
    files: &[FileStats],
    wide: bool,
    sort_by: &str,
    options: RenderOptions,
) -> String {
    let totals = totals(files, sort_by);
    let grand = grand_total(&totals);
    let width = if wide { 109 } else { 79 };
    let capacity = if options.by_file {
        files.len().saturating_mul(96) + totals.len() * 192 + 512
    } else {
        totals.len() * 192 + 512
    };
    let mut s = String::with_capacity(capacity);
    let sorted_by_file = options.by_file.then(|| sorted_files(files, sort_by));
    let lang = env::var("LANG").unwrap_or_default();

    push_border(&mut s, width, &options);
    if wide {
        s.push_str(&format!(
            "{:<33} {:>9} {:>9} {:>8} {:>9} {:>8} {:>10} {:>16}\n",
            "Language",
            "Files",
            "Lines",
            "Blanks",
            "Comments",
            "Code",
            "Complexity",
            "Complexity/Lines"
        ));
    } else {
        s.push_str(&format!(
            "{:<15} {:>9} {:>11} {:>9} {:>9} {:>10} {:>10}\n",
            "Language", "Files", "Lines", "Blanks", "Comments", "Code", "Complexity"
        ));
    }
    push_border(&mut s, width, &options);

    for t in &totals {
        push_total_row(&mut s, t, wide, &lang);
        if options.percent {
            push_percent_row(&mut s, t, &grand, wide);
        }
        if options.character {
            push_character_row(&mut s, t.max_line_length, mean_line_length_total(t));
        }
        if options.by_file {
            push_border(&mut s, width, &options);
            let Some(sorted_files) = &sorted_by_file else {
                continue;
            };
            for f in sorted_files
                .iter()
                .copied()
                .filter(|file| display_language(file) == t.language)
            {
                push_file_row(&mut s, f, wide);
                if options.character {
                    push_character_row(&mut s, f.max_line_length, mean_line_length_file(f));
                }
            }
        }
    }

    push_border(&mut s, width, &options);
    let mut total = grand;
    total.language = "Total".to_string();
    push_total_row(&mut s, &total, wide, &lang);
    push_border(&mut s, width, &options);
    if !options.no_cocomo {
        push_cocomo(&mut s, total.code, &options);
        if !options.no_size && !wide {
            push_border(&mut s, width, &options);
        }
    }
    if options.locomo {
        push_locomo(&mut s, total.code, total.complexity, &options);
        if !options.no_size && !wide {
            push_border(&mut s, width, &options);
        }
    }
    if !options.no_size {
        push_size(&mut s, total.bytes, &options);
    }
    if !options.no_cocomo || options.locomo || !options.no_size {
        push_border(&mut s, width, &options);
    }
    s
}

fn push_total_row(s: &mut String, total: &Total, wide: bool, lang: &str) {
    if wide {
        s.push_str(&format!(
            "{:<33} {:>9} {:>9} {:>8} {:>9} {:>8} {:>10} {:>16.2}\n",
            truncate_for_original(&total.language, 22),
            total.files,
            total.lines,
            total.blanks,
            total.comments,
            total.code,
            total.complexity,
            total.weighted_complexity
        ));
    } else {
        s.push_str(&format!(
            "{:<15} {:>9} {:>11} {:>9} {:>9} {:>10} {:>10}\n",
            truncate_for_original(&total.language, 15),
            localized_usize(total.files, lang),
            localized_usize(total.lines, lang),
            localized_usize(total.blanks, lang),
            localized_usize(total.comments, lang),
            localized_usize(total.code, lang),
            localized_usize(total.complexity, lang)
        ));
    }
}

fn push_file_row(s: &mut String, file: &FileStats, wide: bool) {
    if wide {
        let path = trim_file_path_for_original(&file.path, 42);
        s.push_str(&format!(
            "{:<43} {:>9} {:>8} {:>9} {:>8} {:>10} {:>16.2}\n",
            path,
            file.lines,
            file.blanks,
            file.comments,
            file.code,
            file.complexity,
            complexity_weight(file.complexity, file.code)
        ));
    } else {
        let path = trim_file_path_for_original(&file.path, 26);
        s.push_str(&format!(
            "{:<27} {:>9} {:>9} {:>9} {:>10} {:>10}\n",
            path, file.lines, file.blanks, file.comments, file.code, file.complexity
        ));
    }
}

fn push_percent_row(s: &mut String, total: &Total, grand: &Total, wide: bool) {
    if wide {
        s.push_str(&format!(
            "{:<35} {:>6} {:>9} {:>8} {:>9} {:>8} {:>10} {:>16}\n",
            "Percentage",
            percent(total.files, grand.files),
            percent(total.lines, grand.lines),
            percent(total.blanks, grand.blanks),
            percent(total.comments, grand.comments),
            percent(total.code, grand.code),
            percent(total.complexity, grand.complexity),
            percent(total.complexity, grand.complexity)
        ));
    } else {
        s.push_str(&format!(
            "{:<22} {:>6} {:>9} {:>8} {:>9} {:>8} {:>10}\n",
            "Percentage",
            percent(total.files, grand.files),
            percent(total.lines, grand.lines),
            percent(total.blanks, grand.blanks),
            percent(total.comments, grand.comments),
            percent(total.code, grand.code),
            percent(total.complexity, grand.complexity)
        ));
    }
}

fn push_character_row(s: &mut String, max: usize, mean: usize) {
    s.push_str(&format!("MaxLine / MeanLine {:>6} {:>11}\n", max, mean));
}

fn push_border(s: &mut String, width: usize, options: &RenderOptions) {
    if options.no_hborder {
        return;
    }
    let ch = if options.ci { '-' } else { '─' };
    s.extend(std::iter::repeat(ch).take(width));
    s.push('\n');
}

fn push_cocomo(s: &mut String, code: usize, options: &RenderOptions) {
    let model = cocomo_model(&options.cocomo_project_type);
    let estimates = cocomo_estimates_with_model(code, options, &model);
    let lang = env::var("LANG").unwrap_or_default();
    if options.sloccount_format {
        s.push_str(&format!(
            "Total Physical Source Lines of Code (SLOC)                     = {code}\n"
        ));
        s.push_str(&format!(
            "Development Effort Estimate, Person-Years (Person-Months)      = {:.2} ({:.2})\n",
            estimates.effort / 12.0,
            estimates.effort
        ));
        s.push_str(&format!(
            " (Basic COCOMO model, Person-Months = {:.2}*(KSLOC**{:.2})*{:.2})\n",
            model.a, model.b, options.eaf
        ));
        s.push_str(&format!(
            "Schedule Estimate, Years (Months)                              = {:.2} ({:.2})\n",
            estimates.schedule / 12.0,
            estimates.schedule
        ));
        s.push_str(&format!(
            " (Basic COCOMO model, Months = {:.2}*(person-months**{:.2}))\n",
            model.c, model.d
        ));
        s.push_str(&format!(
            "Estimated Average Number of Developers (Effort/Schedule)       = {:.2}\n",
            estimates.people
        ));
        s.push_str(&format!(
            "Total Estimated Cost to Develop                                = {}{:.0}\n",
            options.currency_symbol, estimates.cost
        ));
        s.push_str(&format!(
            " (average salary = {}{}/year, overhead = {:.2})\n",
            options.currency_symbol, options.avg_wage, options.overhead
        ));
        return;
    }

    s.push_str(&format!(
        "Estimated Cost to Develop ({}) {}{}\n",
        model.label,
        options.currency_symbol,
        localized_i64(estimates.cost as i64, &lang)
    ));
    s.push_str(&format!(
        "Estimated Schedule Effort ({}) {} months\n",
        model.label,
        localized_fixed2(estimates.schedule, &lang)
    ));
    s.push_str(&format!(
        "Estimated People Required ({}) {}\n",
        model.label,
        localized_fixed2(estimates.people, &lang)
    ));
}

fn push_locomo(s: &mut String, code: usize, complexity: usize, options: &RenderOptions) {
    let result = locomo_estimate(code, complexity, options);
    let lang = env::var("LANG").unwrap_or_default();
    s.push_str(&format!("LOCOMO LLM Cost Estimate ({})\n", result.preset));
    s.push_str(&format!(
        "  Tokens Required (in/out) {}M / {}M\n",
        localized_fixed1(result.input_tokens / 1_000_000.0, &lang),
        localized_fixed1(result.output_tokens / 1_000_000.0, &lang)
    ));
    s.push_str(&format!(
        "  Cost to Generate {}{}\n",
        options.currency_symbol,
        localized_fixed0(result.cost, &lang)
    ));
    s.push_str(&format!(
        "  Estimated Cycles {}\n",
        localized_fixed1(result.iteration_factor, &lang)
    ));
    if result.generation_seconds > 86_400.0 {
        s.push_str(&format!(
            "  Generation Time (serial) {} days\n",
            localized_fixed1(result.generation_seconds / 86_400.0, &lang)
        ));
    } else if result.generation_seconds > 3_600.0 {
        s.push_str(&format!(
            "  Generation Time (serial) {} hours\n",
            localized_fixed1(result.generation_seconds / 3_600.0, &lang)
        ));
    } else {
        s.push_str(&format!(
            "  Generation Time (serial) {} minutes\n",
            localized_fixed1(result.generation_seconds / 60.0, &lang)
        ));
    }
    s.push_str(&format!(
        "  Human Review Time {} hours\n",
        localized_fixed1(result.review_hours, &lang)
    ));
    s.push_str("  Disclaimer: rough ballpark for regenerating code using a LLM.\n");
    s.push_str("  Does not account for context reuse, test generation, or heavy debugging.\n");
}

fn push_size(s: &mut String, bytes: usize, options: &RenderOptions) {
    let unit = options.size_unit.to_ascii_lowercase();
    let mut label = unit.to_ascii_uppercase();
    let size = match unit.as_str() {
        "binary" => bytes as f64 / 1_048_576.0,
        "mixed" => bytes as f64 / 1_024_000.0,
        "xkcd-kb" => {
            s.push_str("1000 bytes during leap years, 1024 otherwise\n");
            if is_leap_year(current_year_utc()) {
                bytes as f64 / 1_000_000.0
            } else {
                0.0
            }
        }
        "xkcd-kelly" => {
            s.push_str("compromise between 1000 and 1024 bytes\n");
            bytes as f64 / (1012.0 * 1012.0)
        }
        "xkcd-imaginary" => {
            s.push_str("used in quantum computing\n");
            s.push_str(&format!(
                "Processed {bytes} bytes, ¯\\_(ツ)_/¯ megabytes ({label})\n"
            ));
            return;
        }
        "xkcd-intel" => {
            s.push_str("calculated on pentium F.P.U.\n");
            bytes as f64 / (1023.937528 * 1023.937528)
        }
        "xkcd-drive" => {
            s.push_str("shrinks by 4 bytes every year for marketing reasons\n");
            let year = current_year_utc();
            let bytes_per_kb = (908 - ((year - 2013) * 4)).min(908) as f64;
            bytes as f64 / (bytes_per_kb * bytes_per_kb)
        }
        "xkcd-bakers" => {
            s.push_str("9 bits to the byte since you're such a good customer\n");
            bytes as f64 / (1152.0 * 1152.0)
        }
        _ => {
            label = "SI".to_string();
            bytes as f64 / 1_000_000.0
        }
    };
    s.push_str(&format!(
        "Processed {bytes} bytes, {size:.3} megabytes ({label})\n"
    ));
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn current_year_utc() -> i32 {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0);
    let days = seconds / 86_400;
    civil_year_from_days(days)
}

fn civil_year_from_days(days_since_unix_epoch: i64) -> i32 {
    let z = days_since_unix_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_piece = (5 * day_of_year + 2) / 153;
    let month = month_piece + if month_piece < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    year as i32
}

fn grand_total(totals: &[Total]) -> Total {
    totals.iter().fold(
        Total {
            language: "Total".to_string(),
            ..Total::default()
        },
        |mut acc, total| {
            acc.files += total.files;
            acc.lines += total.lines;
            acc.blanks += total.blanks;
            acc.comments += total.comments;
            acc.code += total.code;
            acc.complexity += total.complexity;
            acc.weighted_complexity += total.weighted_complexity;
            acc.bytes += total.bytes;
            acc.uloc += total.uloc;
            acc.max_line_length = acc.max_line_length.max(total.max_line_length);
            acc.line_length_sum += total.line_length_sum;
            acc.line_length_count += total.line_length_count;
            acc.generated += total.generated;
            acc.minified += total.minified;
            acc
        },
    )
}

fn complexity_weight(complexity: usize, code: usize) -> f64 {
    if code == 0 {
        0.0
    } else {
        complexity as f64 / code as f64 * 100.0
    }
}

fn percent(value: usize, total: usize) -> String {
    if total == 0 {
        "0.0%".to_string()
    } else {
        format!("{:.1}%", value as f64 * 100.0 / total as f64)
    }
}

fn mean_line_length_file(file: &FileStats) -> usize {
    file.line_length_sum
        .checked_div(file.line_length_count)
        .unwrap_or(0)
}

fn mean_line_length_total(total: &Total) -> usize {
    total
        .line_length_sum
        .checked_div(total.line_length_count)
        .unwrap_or(0)
}

fn render_csv(files: &[FileStats], by_file: bool, sort_by: &str) -> String {
    let mut s = String::new();
    if by_file {
        s.push_str("Language,Provider,Filename,Lines,Code,Comments,Blanks,Complexity,Bytes,ULOC\n");
        for f in sorted_files(files, sort_by) {
            s.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{}\n",
                csv(&display_language(f)),
                csv(&f.path),
                csv(file_name(&f.path)),
                f.lines,
                f.code,
                f.comments,
                f.blanks,
                f.complexity,
                f.bytes,
                f.uloc
            ));
        }
    } else {
        s.push_str("Language,Lines,Code,Comments,Blanks,Complexity,Bytes,Files,ULOC\n");
        for t in totals(files, sort_by) {
            s.push_str(&format!(
                "{},{},{},{},{},{},{},{},{}\n",
                csv(&t.language),
                t.lines,
                t.code,
                t.comments,
                t.blanks,
                t.complexity,
                t.bytes,
                t.files,
                t.uloc
            ));
        }
    }
    s
}

fn render_csv_stream(files: &[FileStats], sort_by: &str) -> String {
    let mut s = String::from(
        "Language,Provider,Filename,Lines,Code,Comments,Blanks,Complexity,Bytes,Uloc\n",
    );
    for f in sorted_files(files, sort_by) {
        s.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{}\n",
            csv(&display_language(f)),
            csv_always(&f.path),
            csv_always(file_name(&f.path)),
            f.lines,
            f.code,
            f.comments,
            f.blanks,
            f.complexity,
            f.bytes,
            f.uloc
        ));
    }
    s
}

fn render_json(files: &[FileStats], by_file: bool, sort_by: &str) -> String {
    let summary = json_language_summary(files, by_file, sort_by);
    let mut out = String::with_capacity(summary.len() + 2);
    out.push('[');
    out.push_str(&summary);
    out.push(']');
    out
}

fn render_json2(
    files: &[FileStats],
    by_file: bool,
    sort_by: &str,
    options: &RenderOptions,
) -> String {
    let grand = grand_total(&totals(files, sort_by));
    let estimates = cocomo_estimates(grand.code, options);
    let mut out = format!(
        "{{\"languageSummary\":[{}],\"estimatedCost\":{},\"estimatedScheduleMonths\":{},\"estimatedPeople\":{}}}",
        json_language_summary(files, by_file, sort_by),
        json_float(estimates.cost),
        json_float(estimates.schedule),
        json_float(estimates.people)
    );
    if options.locomo {
        let result = locomo_estimate(grand.code, grand.complexity, options);
        out.pop();
        out.push_str(",\"estimatedLLMCost\":");
        out.push_str(&json_float(result.cost));
        out.push_str(",\"estimatedLLMInputTokens\":");
        out.push_str(&json_float(result.input_tokens));
        out.push_str(",\"estimatedLLMOutputTokens\":");
        out.push_str(&json_float(result.output_tokens));
        out.push_str(",\"estimatedLLMGenerationSeconds\":");
        out.push_str(&json_float(result.generation_seconds));
        out.push_str(",\"estimatedLLMReviewHours\":");
        out.push_str(&json_float(result.review_hours));
        out.push_str(",\"estimatedLLMPreset\":\"");
        push_json_escaped(&mut out, &result.preset);
        out.push_str("\",\"estimatedLLMAverageComplexityMultiplier\":");
        out.push_str(&json_float(result.average_complexity_multiplier));
        out.push_str(",\"estimatedLLMCycles\":");
        out.push_str(&json_float(result.iteration_factor));
        out.push('}');
    }
    out
}

fn json_language_summary(files: &[FileStats], by_file: bool, sort_by: &str) -> String {
    let totals = totals(files, sort_by);
    let files_by_language = by_file.then(|| {
        let mut grouped = BTreeMap::<String, Vec<&FileStats>>::new();
        for file in sorted_files(files, sort_by) {
            grouped
                .entry(display_language(file))
                .or_default()
                .push(file);
        }
        grouped
    });
    let capacity = if by_file {
        files.len().saturating_mul(384) + totals.len() * 256
    } else {
        totals.len() * 256
    };
    let mut out = String::with_capacity(capacity);
    for (index, total) in totals.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        push_json_total(
            &mut out,
            total,
            files_by_language
                .as_ref()
                .and_then(|files| files.get(&total.language))
                .map(Vec::as_slice),
        );
    }
    out
}

fn render_yaml(files: &[FileStats], elapsed_seconds: f64) -> String {
    let totals = totals(files, "name");
    let grand = grand_total(&totals);
    let files_per_second = grand.files as f64 / elapsed_seconds;
    let lines_per_second = grand.lines as f64 / elapsed_seconds;
    let mut s = format!(
        "# https://github.com/boyter/scc/\nheader:\n  url: https://github.com/boyter/scc/\n  version: 3.7.0\n  elapsed_seconds: {}\n  n_files: {}\n  n_lines: {}\n  files_per_second: {}\n  lines_per_second: {}\n",
        yaml_float(elapsed_seconds),
        grand.files,
        grand.lines,
        yaml_float(files_per_second),
        yaml_float(lines_per_second)
    );
    for t in &totals {
        s.push_str(&format!(
            "{}:\n  name: {}\n  code: {}\n  comment: {}\n  blank: {}\n  nFiles: {}\n",
            t.language, t.language, t.code, t.comments, t.blanks, t.files
        ));
    }
    s.push_str(&format!(
        "SUM:\n  code: {}\n  comment: {}\n  blank: {}\n  nFiles: {}\n",
        grand.code, grand.comments, grand.blanks, grand.files
    ));
    s
}

fn render_html(
    files: &[FileStats],
    by_file: bool,
    sort_by: &str,
    table_only: bool,
    options: &RenderOptions,
) -> String {
    let totals = totals(files, sort_by);
    let grand = grand_total(&totals);
    let mut s = String::new();
    if !table_only {
        s.push_str("<html lang=\"en\"><head><meta charset=\"utf-8\" /><title>scc html output</title><style>table { border-collapse: collapse; }td, th { border: 1px solid #999; padding: 0.5rem; text-align: left;}</style></head><body>");
    }
    s.push_str("<table id=\"scc-table\">\n\t<thead><tr>\n\t\t<th>Language</th>\n\t\t<th>Files</th>\n\t\t<th>Lines</th>\n\t\t<th>Blank</th>\n\t\t<th>Comment</th>\n\t\t<th>Code</th>\n\t\t<th>Complexity</th>\n\t\t<th>Bytes</th>\n\t\t<th>Uloc</th>\n\t</tr></thead>\n\t<tbody>");
    let sorted_files = by_file.then(|| sorted_files(files, sort_by));
    for t in &totals {
        push_html_summary_row(&mut s, t, "th");
        if by_file {
            let Some(sorted_files) = &sorted_files else {
                continue;
            };
            for f in sorted_files
                .iter()
                .copied()
                .filter(|file| display_language(file) == t.language)
            {
                push_html_file_row(&mut s, f);
            }
        }
    }
    s.push_str("</tbody>\n\t<tfoot>");
    let mut total = grand;
    total.language = "Total".to_string();
    push_html_summary_row(&mut s, &total, "th");
    let mut has_cost_output = false;
    if !options.no_cocomo {
        let mut cocomo = String::new();
        push_cocomo(&mut cocomo, total.code, options);
        s.push_str(&format!(
            "\n\t<tr>\n\t\t<th colspan=\"9\">{}</th>\n\t</tr>",
            cocomo.replace('\n', "<br>")
        ));
        has_cost_output = true;
    }
    if options.locomo {
        let mut locomo = String::new();
        push_locomo(&mut locomo, total.code, total.complexity, options);
        s.push_str(&format!(
            "\n\t<tr>\n\t\t<th colspan=\"9\">{}</th>\n\t</tr>",
            locomo.replace('\n', "<br>")
        ));
        has_cost_output = true;
    }
    if has_cost_output {
        s.push_str("</tfoot>\n\t</table>");
    } else {
        s.push_str("</tfoot></table>");
    }
    if !table_only {
        s.push_str("</body></html>\n");
    }
    s
}

fn push_html_summary_row(s: &mut String, t: &Total, cell: &str) {
    s.push_str(&format!(
        "<tr>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t\t<{cell}>{}</{cell}>\n\t</tr>",
        esc(&t.language),
        t.files,
        t.lines,
        t.blanks,
        t.comments,
        t.code,
        t.complexity,
        t.bytes,
        t.uloc
    ));
}

fn push_html_file_row(s: &mut String, f: &FileStats) {
    s.push_str(&format!(
        "<tr>\n\t\t<td>{}</td>\n\t\t<td></td>\n\t\t<td>{}</td>\n\t\t<td>{}</td>\n\t\t<td>{}</td>\n\t\t<td>{}</td>\n\t\t<td>{}</td>\n\t\t<td>{}</td>\n\t\t<td>{}</td>\n\t</tr>",
        esc(&f.path),
        f.lines,
        f.blanks,
        f.comments,
        f.code,
        f.complexity,
        f.bytes,
        f.uloc
    ));
}

fn render_sql(
    files: &[FileStats],
    sort_by: &str,
    include_schema: bool,
    project_override: Option<&str>,
    options: &RenderOptions,
) -> String {
    let totals = totals(files, sort_by);
    let grand = grand_total(&totals);
    let project = project_override
        .map(str::to_string)
        .unwrap_or_else(|| sql_project(files));
    let estimates = cocomo_estimates(grand.code, options);
    let mut s = String::new();
    if include_schema {
        s.push_str(
            "create table metadata (   -- github.com/boyter/scc v 3.7.0\n             timestamp text,\n             Project   text,\n             elapsed_s real,\n             estimated_cost real,\n             estimated_schedule_months real,\n             estimated_people real);\ncreate table t        (\n             Project       text   ,\n             Language      text   ,\n             File          text   ,\n             File_dirname  text   ,\n             File_basename text   ,\n             nByte         integer,\n             nBlank        integer,\n             nComment      integer,\n             nCode         integer,\n             nComplexity   integer,\n             nUloc         integer    \n);\n",
        );
    } else {
        s.push('\n');
    }
    s.push_str("begin transaction;\n");
    let mut insert_count = 0usize;
    for f in sorted_files(files, sort_by) {
        let dirname = file_dirname(&f.path);
        insert_count += 1;
        s.push_str(&format!(
            "insert into t values('{}', '{}', '{}', '{}', '{}', {}, {}, {}, {}, {}, {});\n",
            sql_escape(&project),
            sql_escape(&display_language(f)),
            sql_escape(&f.path),
            sql_escape(&dirname),
            sql_escape(file_name(&f.path)),
            f.bytes,
            f.blanks,
            f.comments,
            f.code,
            f.complexity,
            f.uloc
        ));
        if insert_count == 1000 {
            s.push_str("commit;\nbegin transaction;\n");
            insert_count = 0;
        }
    }
    s.push_str("commit;\nbegin transaction;\n");
    let timestamp = if options.timestamp.is_empty() {
        "1970-01-01 00:00:00"
    } else {
        options.timestamp.as_str()
    };
    s.push_str(&format!(
        "insert into metadata values('{}', '{}', {:.6}, {:.6}, {:.6}, {:.6});\n",
        sql_escape(timestamp),
        sql_escape(&project),
        options.elapsed_seconds,
        estimates.cost,
        estimates.schedule,
        estimates.people
    ));
    s.push_str("commit;");
    if options.locomo {
        let result = locomo_estimate(grand.code, grand.complexity, options);
        s.push_str("\nbegin transaction;");
        s.push_str(&format!(
            "\ninsert into locomo_metadata values('{}', '{}', {:.6}, {:.6}, {:.6}, {:.6}, {:.6}, '{}', {:.6});",
            sql_escape(timestamp),
            sql_escape(&project),
            result.cost,
            result.input_tokens,
            result.output_tokens,
            result.generation_seconds,
            result.review_hours,
            sql_escape(&result.preset),
            result.iteration_factor,
        ));
        s.push_str("\ncommit;");
    }
    s
}

fn render_openmetrics(files: &[FileStats], by_file: bool, sort_by: &str) -> String {
    let mut s = String::from(
        "# TYPE scc_files gauge\n# HELP scc_files Number of sourcecode files.\n# TYPE scc_lines gauge\n# HELP scc_lines Number of lines.\n# TYPE scc_code gauge\n# HELP scc_code Number of lines of actual code.\n# TYPE scc_comments gauge\n# HELP scc_comments Number of comments.\n# TYPE scc_blanks gauge\n# HELP scc_blanks Number of blank lines.\n# TYPE scc_complexity gauge\n# HELP scc_complexity Code complexity.\n# TYPE scc_bytes gauge\n# UNIT scc_bytes bytes\n# HELP scc_bytes Size in bytes.\n",
    );
    if by_file {
        for f in sorted_files(files, sort_by) {
            let lang = esc(&display_language(f));
            let path = esc(&f.path);
            s.push_str(&format!(
                "scc_lines{{language=\"{lang}\",file=\"{path}\"}} {}\n",
                f.lines
            ));
            s.push_str(&format!(
                "scc_code{{language=\"{lang}\",file=\"{path}\"}} {}\n",
                f.code
            ));
            s.push_str(&format!(
                "scc_comments{{language=\"{lang}\",file=\"{path}\"}} {}\n",
                f.comments
            ));
            s.push_str(&format!(
                "scc_blanks{{language=\"{lang}\",file=\"{path}\"}} {}\n",
                f.blanks
            ));
            s.push_str(&format!(
                "scc_complexity{{language=\"{lang}\",file=\"{path}\"}} {}\n",
                f.complexity
            ));
            s.push_str(&format!(
                "scc_bytes{{language=\"{lang}\",file=\"{path}\"}} {}\n",
                f.bytes
            ));
        }
        s.push_str("# EOF");
        return s;
    }
    for t in totals(files, sort_by) {
        let language = esc(&t.language);
        s.push_str(&format!(
            "scc_files{{language=\"{language}\"}} {}\n",
            t.files
        ));
        s.push_str(&format!(
            "scc_lines{{language=\"{language}\"}} {}\n",
            t.lines
        ));
        s.push_str(&format!("scc_code{{language=\"{language}\"}} {}\n", t.code));
        s.push_str(&format!(
            "scc_comments{{language=\"{language}\"}} {}\n",
            t.comments
        ));
        s.push_str(&format!(
            "scc_blanks{{language=\"{language}\"}} {}\n",
            t.blanks
        ));
        s.push_str(&format!(
            "scc_complexity{{language=\"{language}\"}} {}\n",
            t.complexity
        ));
        s.push_str(&format!(
            "scc_bytes{{language=\"{language}\"}} {}\n",
            t.bytes
        ));
    }
    s
}

fn display_language(file: &FileStats) -> String {
    if file.generated {
        format!("{} (gen)", file.language)
    } else if file.minified {
        format!("{} (min)", file.language)
    } else {
        file.language.clone()
    }
}

fn file_name(path: &str) -> &str {
    std::path::Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(path)
}

fn sort_totals(totals: &mut [Total], sort_by: &str) {
    totals.sort_by(|a, b| {
        let tie = || a.language.cmp(&b.language);
        match sort_by {
            "name" | "names" | "language" | "languages" | "lang" | "langs" => tie(),
            "line" | "lines" => b.lines.cmp(&a.lines).then_with(tie),
            "blank" | "blanks" => b.blanks.cmp(&a.blanks).then_with(tie),
            "code" | "codes" => b.code.cmp(&a.code).then_with(tie),
            "comment" | "comments" => b.comments.cmp(&a.comments).then_with(tie),
            "complexity" | "complexitys" | "comp" => b.complexity.cmp(&a.complexity).then_with(tie),
            "byte" | "bytes" => b.bytes.cmp(&a.bytes).then_with(tie),
            "file" | "files" | "" => b.files.cmp(&a.files).then_with(tie),
            _ => b.files.cmp(&a.files).then_with(tie),
        }
    });
}

fn sorted_files<'a>(files: &'a [FileStats], sort_by: &str) -> Vec<&'a FileStats> {
    let mut sorted = files.iter().collect::<Vec<_>>();
    sorted.sort_by(|a, b| {
        let path_tie = || a.path.cmp(&b.path);
        match sort_by {
            "language" | "languages" | "lang" | "langs" => {
                a.language.cmp(&b.language).then_with(path_tie)
            }
            "line" | "lines" => b.lines.cmp(&a.lines).then_with(path_tie),
            "blank" | "blanks" => b.blanks.cmp(&a.blanks).then_with(path_tie),
            "code" | "codes" => b.code.cmp(&a.code).then_with(path_tie),
            "comment" | "comments" => b.comments.cmp(&a.comments).then_with(path_tie),
            "complexity" | "complexitys" | "comp" => {
                b.complexity.cmp(&a.complexity).then_with(path_tie)
            }
            "byte" | "bytes" => b.bytes.cmp(&a.bytes).then_with(path_tie),
            "name" | "names" | "" => a.path.cmp(&b.path),
            _ => a.path.cmp(&b.path),
        }
    });
    sorted
}

fn push_json_file(s: &mut String, f: &FileStats) {
    let language = display_language(f);
    let extension = file_extension(&f.path);
    s.push_str("{\"Language\":\"");
    push_json_escaped(s, &language);
    s.push_str("\",\"PossibleLanguages\":[\"");
    push_json_escaped(s, &language);
    s.push_str("\"],\"Filename\":\"");
    push_json_escaped(s, file_name(&f.path));
    s.push_str("\",\"Extension\":\"");
    push_json_escaped(s, &extension);
    s.push_str("\",\"Location\":\"");
    push_json_escaped(s, &f.path);
    let _ = write!(
        s,
        "\",\"Symlocation\":\"\",\"Bytes\":{},\"Lines\":{},\"Code\":{},\"Comment\":{},\"Blank\":{},\"Complexity\":{},\"WeightedComplexity\":0,\"Hash\":null,\"Binary\":false,\"Minified\":{},\"Generated\":{},\"EndPoint\":0,\"Uloc\":{}}}",
        f.bytes,
        f.lines,
        f.code,
        f.comments,
        f.blanks,
        f.complexity,
        f.minified,
        f.generated,
        f.uloc
    );
}

fn push_json_total(s: &mut String, t: &Total, files: Option<&[&FileStats]>) {
    s.push_str("{\"Name\":\"");
    push_json_escaped(s, &t.language);
    let _ = write!(
        s,
        "\",\"Bytes\":{},\"CodeBytes\":0,\"Lines\":{},\"Code\":{},\"Comment\":{},\"Blank\":{},\"Complexity\":{},\"Count\":{},\"WeightedComplexity\":0,\"Files\":[",
        t.bytes, t.lines, t.code, t.comments, t.blanks, t.complexity, t.files
    );
    if let Some(files) = files {
        for (index, file) in files.iter().enumerate() {
            if index > 0 {
                s.push(',');
            }
            push_json_file(s, file);
        }
    }
    let _ = write!(s, "],\"LineLength\":null,\"ULOC\":{}}}", t.uloc);
}

fn push_json_escaped(s: &mut String, value: &str) {
    for ch in value.chars() {
        match ch {
            '\\' => s.push_str("\\\\"),
            '"' => s.push_str("\\\""),
            _ => s.push(ch),
        }
    }
}

fn file_extension(path: &str) -> String {
    std::path::Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("")
        .to_string()
}

fn file_dirname(path: &str) -> String {
    std::path::Path::new(path)
        .parent()
        .map(|parent| {
            let mut parent = parent.to_string_lossy().to_string();
            if !parent.ends_with('/') {
                parent.push('/');
            }
            parent
        })
        .unwrap_or_default()
}

fn sql_project(files: &[FileStats]) -> String {
    files
        .first()
        .map(|file| {
            std::path::Path::new(&file.path)
                .parent()
                .and_then(|parent| parent.to_str())
                .unwrap_or(".")
                .to_string()
        })
        .unwrap_or_else(|| ".".to_string())
}

fn sql_escape(value: &str) -> String {
    value.replace('\0', "").replace('\'', "''")
}

#[derive(Debug, Clone)]
struct CocomoModel {
    label: String,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
}

#[derive(Debug, Clone, Copy)]
struct CocomoEstimate {
    effort: f64,
    cost: f64,
    schedule: f64,
    people: f64,
}

#[derive(Debug, Clone, Copy)]
struct LocomoPreset {
    name: &'static str,
    input_price: f64,
    output_price: f64,
    tps: f64,
}

#[derive(Debug, Clone)]
struct LocomoEstimate {
    input_tokens: f64,
    output_tokens: f64,
    cost: f64,
    generation_seconds: f64,
    review_hours: f64,
    average_complexity_multiplier: f64,
    iteration_factor: f64,
    preset: String,
}

fn cocomo_model(project_type: &str) -> CocomoModel {
    match project_type.to_ascii_lowercase().as_str() {
        "organic" => CocomoModel {
            label: "organic".to_string(),
            a: 2.4,
            b: 1.05,
            c: 2.5,
            d: 0.38,
        },
        "semi-detached" => CocomoModel {
            label: "semi-detached".to_string(),
            a: 3.0,
            b: 1.12,
            c: 2.5,
            d: 0.35,
        },
        "embedded" => CocomoModel {
            label: "embedded".to_string(),
            a: 3.6,
            b: 1.20,
            c: 2.5,
            d: 0.32,
        },
        _ => custom_cocomo_model(project_type).unwrap_or_else(|| cocomo_model("organic")),
    }
}

fn custom_cocomo_model(project_type: &str) -> Option<CocomoModel> {
    let parts = project_type.split(',').collect::<Vec<_>>();
    if parts.len() != 5 {
        return None;
    }
    let a = parts[1].parse().ok()?;
    let b = parts[2].parse().ok()?;
    let c = parts[3].parse().ok()?;
    let d = parts[4].parse().ok()?;
    Some(CocomoModel {
        label: project_type.to_string(),
        a,
        b,
        c,
        d,
    })
}

fn cocomo_estimates(code: usize, options: &RenderOptions) -> CocomoEstimate {
    let model = cocomo_model(&options.cocomo_project_type);
    cocomo_estimates_with_model(code, options, &model)
}

fn cocomo_estimates_with_model(
    code: usize,
    options: &RenderOptions,
    model: &CocomoModel,
) -> CocomoEstimate {
    let effort = model.a * (code as f64 / 1_000.0).powf(model.b) * options.eaf;
    let schedule = model.c * (model.d * effort.ln()).exp();
    let people = if schedule > 0.0 {
        effort / schedule
    } else {
        0.0
    };
    let monthly_wage = (options.avg_wage / 12) as f64;
    let cost = effort * monthly_wage * options.overhead;
    CocomoEstimate {
        effort,
        cost,
        schedule,
        people,
    }
}

fn json_float(value: f64) -> String {
    if value.is_finite() {
        format!("{value}")
    } else {
        "0".to_string()
    }
}

fn locomo_preset(name: &str) -> LocomoPreset {
    match name.to_ascii_lowercase().as_str() {
        "large" => LocomoPreset {
            name: "large",
            input_price: 10.0,
            output_price: 30.0,
            tps: 30.0,
        },
        "small" => LocomoPreset {
            name: "small",
            input_price: 0.5,
            output_price: 2.0,
            tps: 100.0,
        },
        "local" => LocomoPreset {
            name: "local",
            input_price: 0.0,
            output_price: 0.0,
            tps: 15.0,
        },
        _ => LocomoPreset {
            name: "medium",
            input_price: 3.0,
            output_price: 15.0,
            tps: 50.0,
        },
    }
}

fn locomo_estimate(code: usize, complexity: usize, options: &RenderOptions) -> LocomoEstimate {
    let preset = locomo_preset(&options.locomo_preset);
    let input_price = options.locomo_input_price.unwrap_or(preset.input_price);
    let output_price = options.locomo_output_price.unwrap_or(preset.output_price);
    let tps = options
        .locomo_tps
        .filter(|value| *value > 0.0)
        .unwrap_or(preset.tps);
    let mut tokens_per_line = 10.0;
    let mut base_input_per_line = 20.0;
    let mut complexity_weight = 5.0;
    let mut base_iterations = 1.5;
    let mut iteration_weight = 2.0;
    parse_locomo_config(
        &options.locomo_config,
        &mut tokens_per_line,
        &mut base_input_per_line,
        &mut complexity_weight,
        &mut base_iterations,
        &mut iteration_weight,
    );

    let density = if code == 0 {
        0.0
    } else {
        complexity as f64 / code as f64
    };
    let sqrt_density = density.sqrt();
    let complexity_factor = 1.0 + sqrt_density * complexity_weight;
    let mut iteration_factor = base_iterations + sqrt_density * iteration_weight;
    if let Some(cycles) = options.locomo_cycles.filter(|value| *value > 0.0) {
        iteration_factor = cycles;
    }
    let output_tokens = code as f64 * tokens_per_line * iteration_factor;
    let input_tokens = code as f64 * base_input_per_line * complexity_factor * iteration_factor;
    let cost =
        (input_tokens / 1_000_000.0) * input_price + (output_tokens / 1_000_000.0) * output_price;
    let generation_seconds = if tps > 0.0 { output_tokens / tps } else { 0.0 };
    let review_hours = code as f64 * options.locomo_review / 60.0;

    LocomoEstimate {
        input_tokens,
        output_tokens,
        cost,
        generation_seconds,
        review_hours,
        average_complexity_multiplier: complexity_factor * iteration_factor,
        iteration_factor,
        preset: preset.name.to_string(),
    }
}

fn parse_locomo_config(
    config: &str,
    tokens_per_line: &mut f64,
    base_input_per_line: &mut f64,
    complexity_weight: &mut f64,
    iterations: &mut f64,
    iteration_weight: &mut f64,
) {
    if config.is_empty() {
        return;
    }
    let parts = config.split(',').collect::<Vec<_>>();
    if parts.len() != 5 {
        return;
    }
    let parsed = parts
        .iter()
        .map(|part| part.trim().parse::<f64>())
        .collect::<Result<Vec<_>, _>>();
    let Ok(values) = parsed else {
        return;
    };
    *tokens_per_line = values[0];
    *base_input_per_line = values[1];
    *complexity_weight = values[2];
    *iterations = values[3];
    *iteration_weight = values[4];
}

fn localized_i64(value: i64, lang: &str) -> String {
    if !uses_grouping_decimal_comma(lang) {
        return value.to_string();
    }
    let sign = if value < 0 { "-" } else { "" };
    let digits = value.unsigned_abs().to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push('\u{00a0}');
        }
        grouped.push(ch);
    }
    format!("{sign}{}", grouped.chars().rev().collect::<String>())
}

fn localized_usize(value: usize, lang: &str) -> String {
    localized_i64(value as i64, lang)
}

fn localized_fixed0(value: f64, lang: &str) -> String {
    localized_i64(value.round() as i64, lang)
}

fn localized_fixed1(value: f64, lang: &str) -> String {
    let value = format!("{value:.1}");
    if uses_grouping_decimal_comma(lang) {
        value.replace('.', ",")
    } else {
        value
    }
}

fn localized_fixed2(value: f64, lang: &str) -> String {
    let value = format!("{value:.2}");
    if uses_grouping_decimal_comma(lang) {
        value.replace('.', ",")
    } else {
        value
    }
}

fn yaml_float(value: f64) -> String {
    if value.is_nan() {
        return ".nan".to_string();
    }
    if value == f64::INFINITY {
        return ".inf".to_string();
    }
    if value == f64::NEG_INFINITY {
        return "-.inf".to_string();
    }
    if value == 0.0 {
        return "0".to_string();
    }
    let abs = value.abs();
    if !(1e-4..1e6).contains(&abs) {
        return normalize_go_exponent(format!("{value:e}"));
    }
    format!("{value}")
}

fn normalize_go_exponent(mut value: String) -> String {
    let Some(index) = value.find('e') else {
        return value;
    };
    let exponent = value[index + 1..].parse::<i32>().unwrap_or(0);
    value.truncate(index);
    if value.contains('.') {
        while value.ends_with('0') {
            value.pop();
        }
        if value.ends_with('.') {
            value.pop();
        }
    }
    let sign = if exponent < 0 { '-' } else { '+' };
    format!("{value}e{sign}{:02}", exponent.unsigned_abs())
}

fn uses_grouping_decimal_comma(lang: &str) -> bool {
    matches!(
        lang.split(['.', '_', '-']).next().unwrap_or_default(),
        "ru" | "be" | "uk"
    )
}

fn truncate_for_original(value: &str, limit: usize) -> String {
    if value.len() <= limit {
        return value.to_string();
    }
    let prefix_len = limit.saturating_sub(1);
    let mut end = prefix_len.min(value.len());
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &value[..end])
}

fn trim_file_path_for_original(value: &str, limit: usize) -> String {
    let chars = value.chars().collect::<Vec<_>>();
    if chars.len() <= limit {
        return value.to_string();
    }
    let keep = limit.saturating_sub(1);
    let start = chars.len().saturating_sub(keep);
    let suffix = chars[start..].iter().collect::<String>().trim().to_string();
    format!("~{suffix}")
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}
fn csv(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn csv_always(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cocomo_json2_float_strings_match_original_examples_fixture() {
        let options = RenderOptions {
            avg_wage: 56_286,
            overhead: 2.4,
            eaf: 1.0,
            cocomo_project_type: "organic".to_string(),
            ..RenderOptions::default()
        };
        let estimates = cocomo_estimates(19_261, &options);
        assert_eq!(json_float(estimates.cost), "603264.9578102321");
        assert_eq!(json_float(estimates.schedule), "11.35029460732855");
        assert_eq!(json_float(estimates.people), "4.721901032234935");
    }

    #[test]
    fn cocomo_human_output_uses_original_lang_locale_shape() {
        assert_eq!(localized_i64(603_264, "ru_RU.UTF-8"), "603\u{00a0}264");
        assert_eq!(localized_fixed2(11.350_294, "ru_RU.UTF-8"), "11,35");
        assert_eq!(localized_i64(603_264, "C.UTF-8"), "603264");
        assert_eq!(localized_fixed2(11.350_294, "C.UTF-8"), "11.35");
    }

    #[test]
    fn tabular_names_and_numbers_match_original_shapes() {
        assert_eq!(
            truncate_for_original("CloudFormation (JSON)", 15),
            "CloudFormation…"
        );
        assert_eq!(
            truncate_for_original("WebGPU Enhanced Shading Language", 22),
            "WebGPU Enhanced Shadi…"
        );
        assert_eq!(localized_usize(61_602, "ru_RU.UTF-8"), "61\u{00a0}602");
    }

    #[test]
    fn cloc_yaml_float_format_matches_go_yaml_shape() {
        assert_eq!(yaml_float(0.008), "0.008");
        assert_eq!(yaml_float(18_625.0), "18625");
        assert_eq!(yaml_float(8_490_500.0), "8.4905e+06");
        assert_eq!(yaml_float(0.000_012_3), "1.23e-05");
        assert_eq!(yaml_float(f64::INFINITY), ".inf");
    }

    #[test]
    fn locomo_estimate_matches_original_default_shape() {
        let options = RenderOptions {
            locomo_preset: "medium".to_string(),
            locomo_review: 0.01,
            ..RenderOptions::default()
        };
        let result = locomo_estimate(19_261, 2_143, &options);
        assert_eq!(json_float(result.cost), "12.942473728597967");
        assert_eq!(json_float(result.input_tokens), "2227116.3890041537");
        assert_eq!(json_float(result.output_tokens), "417408.3041057004");
        assert_eq!(json_float(result.iteration_factor), "2.1671164742521176");
        assert_eq!(result.preset, "medium");
    }
}
