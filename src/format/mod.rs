pub mod csv;
pub mod html;
pub mod json;
pub mod openmetrics;
pub mod sql;
pub mod tabular;
pub mod yaml;

use crate::{config::Config, error::CliError, model::FileSummary};

pub fn render(files: &[FileSummary], config: &Config) -> Result<String, CliError> {
    match config.format.to_ascii_lowercase().as_str() {
        "tabular" => Ok(tabular::render(files, config.by_file)),
        "wide" => Ok(tabular::render(files, config.by_file)),
        "json" | "json2" => Ok(json::render(files)),
        "csv" | "csv-stream" => Ok(csv::render(files)),
        "cloc-yaml" | "cloc-yml" => Ok(yaml::render(files)),
        "html" | "html-table" => Ok(html::render(files)),
        "sql" | "sql-insert" => Ok(sql::render(files)),
        "openmetrics" => Ok(openmetrics::render(files)),
        other => Err(CliError::stderr(format!(
            "Error: invalid output format: {}\n",
            other
        ))),
    }
}
