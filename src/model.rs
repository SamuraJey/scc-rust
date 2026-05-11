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
    pub generated: bool,
    pub minified: bool,
}
