#[derive(Debug, Clone)]
pub struct Config {
    pub paths: Vec<String>,
    pub format: String,
    pub by_file: bool,
    pub ci: bool,
    pub no_complexity: bool,
    pub output: Option<String>,
    pub languages: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            paths: vec![".".to_string()],
            format: "tabular".to_string(),
            by_file: false,
            ci: false,
            no_complexity: false,
            output: None,
            languages: false,
        }
    }
}
