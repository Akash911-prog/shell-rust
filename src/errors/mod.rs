use std::io;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ShellError {
    #[error("{0}: command not found")]
    NotFoundError(String),
    #[error("{cmd}: {source}")]
    IO { cmd: String, source: io::Error },
    #[error("No input")]
    NoInput,
    #[error("PATH is not set")]
    PathNotSet,
}
