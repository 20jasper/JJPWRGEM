use displaydoc::Display;
use jjpwrgem_ui::BasicErrorMessage;

use crate::docs::{get_docs_snapshot, strip_front_matter};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Display, Debug, PartialEq, Eq, Clone)]
pub enum Error {
    /// expected non empty input from stdin
    NonEmptyStdinRequired,
    /// failed to read from stdin: {0}
    StdinRead(String),
    /// failed to read schema `{path}`: {error}
    SchemaRead { path: String, error: String },
}

impl std::error::Error for Error {}

impl Error {
    fn get_help(&self) -> Option<String> {
        match self {
            Error::NonEmptyStdinRequired => Some(format!(
                "pipe data to stdin like so\n{}",
                strip_front_matter(get_docs_snapshot!("check_success"))
            )),
            Error::StdinRead(_) | Error::SchemaRead { .. } => None,
        }
    }
}
impl From<Error> for BasicErrorMessage {
    fn from(value: Error) -> Self {
        let error = value.to_string();
        let help = value.get_help();
        BasicErrorMessage { error, help }
    }
}
