mod csv;
mod estimates;
mod html;
mod json;
mod localization;
mod model;
mod openmetrics;
mod sql;
mod tabular;
mod text;
mod yaml;

use crate::model::FileStats;

pub(crate) use estimates::{cocomo_estimates, locomo_estimate};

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
        "tabular" | "wide" => Ok(tabular::render_tabular(
            files,
            format == "wide",
            sort_by,
            options,
        )),
        "json" => Ok(json::render_json(files, options.by_file, sort_by)),
        "json2" => Ok(json::render_json2(
            files,
            options.by_file,
            sort_by,
            &options,
        )),
        "csv" => Ok(csv::render_csv(files, options.by_file, sort_by)),
        "csv-stream" => Ok(csv::render_csv_stream(files, sort_by)),
        "cloc-yaml" | "cloc-yml" => Ok(yaml::render_yaml(files, options.elapsed_seconds)),
        "html" => Ok(html::render_html(
            files,
            options.by_file,
            sort_by,
            false,
            &options,
        )),
        "html-table" => Ok(html::render_html(
            files,
            options.by_file,
            sort_by,
            true,
            &options,
        )),
        "sql" => Ok(sql::render_sql(
            files,
            sort_by,
            true,
            options.sql_project.as_deref(),
            &options,
        )),
        "sql-insert" => Ok(sql::render_sql(
            files,
            sort_by,
            false,
            options.sql_project.as_deref(),
            &options,
        )),
        "openmetrics" => Ok(openmetrics::render_openmetrics(
            files,
            options.by_file,
            sort_by,
        )),
        _ => Ok(tabular::render_tabular(files, false, sort_by, options)),
    }
}

#[cfg(test)]
mod tests {
    use super::estimates::{cocomo_estimates, locomo_estimate};
    use super::localization::{localized_fixed2, localized_i64, localized_usize, yaml_float};
    use super::text::{json_float, truncate_for_original};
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
