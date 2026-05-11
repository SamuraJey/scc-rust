#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LanguageSummary {
    pub language: String,
    pub files: usize,
    pub lines: usize,
    pub blanks: usize,
    pub comments: usize,
    pub code: usize,
    pub complexity: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileSummary {
    pub path: String,
    pub language: String,
    pub lines: usize,
    pub blanks: usize,
    pub comments: usize,
    pub code: usize,
    pub complexity: usize,
}
