use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

use super::config::{default_worker_count, RunConfig};

pub(super) fn emit_startup_diagnostics(config: &RunConfig) {
    if config.debug {
        debug_log(format!(
            "Path Deny List: {}",
            display_sorted_set(&config.exclude_dir)
        ));
        debug_log(format!("Sort By: {}", sort_label(&config.sort_by)));
        debug_log(format!(
            "White List: {}",
            display_sorted_set(&config.include_ext)
        ));
        debug_log(format!("Files Output: {}", config.by_file));
        debug_log(format!("Verbose: {}", config.verbose));
        debug_log(format!("Duplicates Detection: {}", config.no_duplicates));
        debug_log(format!("Complexity Calculation: {}", !config.no_complexity));
        debug_log(format!("Wide: {}", config.format == "wide"));
        debug_log(format!("Average Wage: {}", config.avg_wage));
        debug_log(format!("Cocomo: {}", !config.no_cocomo));
        debug_log(format!("Locomo: {}", config.locomo));
        debug_log(format!(
            "Minified/Generated Detection: {}/{}",
            config.detect_minified, config.detect_generated
        ));
        debug_log(format!(
            "Ignore Minified/Generated: {}/{}",
            config.ignore_minified, config.ignore_generated
        ));
        debug_log(format!("IncludeSymLinks: {}", config.include_symlinks));
        debug_log(format!("Uloc: {}", config.uloc));
        debug_log(format!("Dryness: {}", config.dryness));
        debug_log(format!("NumCPU: {}", default_worker_count()));
        debug_log(format!("SortBy: {}", sort_label(&config.sort_by)));
        debug_log(format!(
            "PathDenyList: {}",
            display_sorted_set(&config.exclude_dir)
        ));
    }
    if config.trace {
        trace_log("nanoseconds build extension to language: 0");
        trace_log("configured to lazy load language features");
    }
}

fn sort_label(sort_by: &str) -> &str {
    if sort_by.is_empty() {
        "files"
    } else {
        sort_by
    }
}

fn display_sorted_set(set: &HashSet<String>) -> String {
    let mut values = set.iter().map(String::as_str).collect::<Vec<_>>();
    values.sort_unstable();
    format!("[{}]", values.join(" "))
}

pub(super) fn debug_log(message: impl AsRef<str>) {
    println!("DEBUG {}: {}", timestamp_utc(), message.as_ref());
}

pub(super) fn trace_log(message: impl AsRef<str>) {
    println!("TRACE {}: {}", timestamp_utc(), message.as_ref());
}

pub(super) fn error_log(message: impl AsRef<str>) {
    eprintln!("ERROR {}: {}", timestamp_utc(), message.as_ref());
}

pub(super) fn original_regex_error(pattern: &str, fallback: &str) -> String {
    if has_unclosed_bracket(pattern) {
        format!("error parsing regexp: missing closing ]: `{pattern}`")
    } else {
        format!("error parsing regexp: {fallback}")
    }
}

fn has_unclosed_bracket(pattern: &str) -> bool {
    let mut escaped = false;
    let mut open = false;
    for ch in pattern.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '[' if !open => open = true,
            ']' if open => open = false,
            _ => {}
        }
    }
    open
}

fn timestamp_utc() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0);
    let days = seconds.div_euclid(86_400);
    let seconds_of_day = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_date_from_days(days);
    let hour = seconds_of_day / 3_600;
    let minute = (seconds_of_day % 3_600) / 60;
    let second = seconds_of_day % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

pub(super) fn sql_timestamp_utc() -> String {
    timestamp_utc().trim_end_matches('Z').replace('T', " ")
}

fn civil_date_from_days(days_since_unix_epoch: i64) -> (i32, u32, u32) {
    let z = days_since_unix_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_piece = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_piece + 2) / 5 + 1;
    let month = month_piece + if month_piece < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    (year as i32, month as u32, day as u32)
}
