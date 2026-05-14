use std::env;

use crate::model::FileStats;

use super::estimates::{cocomo_estimates_with_model, cocomo_model, locomo_estimate};
use super::localization::{
    localized_fixed0, localized_fixed1, localized_fixed2, localized_i64, localized_usize,
};
use super::model::{
    complexity_weight, display_language, grand_total, mean_line_length_file,
    mean_line_length_total, percent, sorted_files, totals, Total,
};
use super::text::{trim_file_path_for_original, truncate_for_original};
use super::RenderOptions;

pub(super) fn render_tabular(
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

pub(super) fn push_cocomo(s: &mut String, code: usize, options: &RenderOptions) {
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

pub(super) fn push_locomo(s: &mut String, code: usize, complexity: usize, options: &RenderOptions) {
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
