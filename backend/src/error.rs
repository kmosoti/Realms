use std::fmt;
#[derive(Debug)]
pub enum Error {
    Invalid(String),
    Conflict(String),
    Missing(String),
    Busy,
    Internal,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(s) | Self::Missing(s) | Self::Conflict(s) => f.write_str(s),
            Self::Busy => f.write_str("database busy"),
            Self::Internal => f.write_str("database operation failed"),
        }
    }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;
