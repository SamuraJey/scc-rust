use super::model::Language;

pub static LANGUAGES: &[Language] = &[
    Language {
        name: "Go",
        extensions: &["go"],
        line_comments: &["//"],
    },
    Language {
        name: "Rust",
        extensions: &["rs"],
        line_comments: &["//"],
    },
    Language {
        name: "JavaScript",
        extensions: &["js", "mjs", "cjs"],
        line_comments: &["//"],
    },
    Language {
        name: "Python",
        extensions: &["py"],
        line_comments: &["#"],
    },
    Language {
        name: "Markdown",
        extensions: &["md"],
        line_comments: &[],
    },
    Language {
        name: "Plain Text",
        extensions: &["txt"],
        line_comments: &[],
    },
];
