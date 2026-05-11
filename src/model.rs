#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileStats {
    pub path: String,
    pub language: String,
    pub lines: usize,
    pub blanks: usize,
    pub comments: usize,
    pub code: usize,
    pub complexity: usize,
    pub bytes: usize,
    pub uloc: usize,
    pub max_line_length: usize,
    pub line_length_sum: usize,
    pub line_length_count: usize,
    pub generated: bool,
    pub minified: bool,
}
