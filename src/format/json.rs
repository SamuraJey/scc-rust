use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::model::FileStats;

use super::estimates::{cocomo_estimates, locomo_estimate};
use super::model::{display_language, grand_total, sorted_files, totals, Total};
use super::model::{file_extension, file_name};
use super::text::json_float;
use super::RenderOptions;

pub(super) fn render_json(files: &[FileStats], by_file: bool, sort_by: &str) -> String {
    let summary = json_language_summary(files, by_file, sort_by);
    let mut out = String::with_capacity(summary.len() + 2);
    out.push('[');
    out.push_str(&summary);
    out.push(']');
    out
}

pub(super) fn render_json2(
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
