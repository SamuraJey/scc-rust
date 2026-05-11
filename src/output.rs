use crate::{config::Config, error::CliError};
use std::fs;

pub fn write(rendered: &str, config: &Config) -> Result<(), CliError> {
    if let Some(path) = &config.output {
        fs::write(path, rendered).map_err(|e| CliError::stderr(format!("{}\n", e)))?;
        println!("results written to {}", path);
    } else {
        print!("{}", rendered);
    }
    Ok(())
}
