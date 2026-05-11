use crate::exit::ExitCode;

#[derive(Debug)]
pub enum Stream {
    Stdout,
    Stderr,
}

#[derive(Debug)]
pub struct CliError {
    pub code: ExitCode,
    pub stream: Stream,
    pub message: String,
}

impl CliError {
    pub fn stderr(message: impl Into<String>) -> Self {
        Self {
            code: ExitCode::Failure,
            stream: Stream::Stderr,
            message: message.into(),
        }
    }
    pub fn stdout(message: impl Into<String>) -> Self {
        Self {
            code: ExitCode::Failure,
            stream: Stream::Stdout,
            message: message.into(),
        }
    }
    pub fn emit(&self) {
        match self.stream {
            Stream::Stdout => print!("{}", self.message),
            Stream::Stderr => eprint!("{}", self.message),
        }
    }
}
