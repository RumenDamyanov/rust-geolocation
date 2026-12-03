/// Errors returned while reading visitor headers.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    /// A required text field was empty.
    #[error("{0} is required")]
    Required(&'static str),

    /// A country code was not two letters.
    #[error("country code must be two letters: {0}")]
    InvalidCountry(String),
}
