use std::fmt;

#[derive(Debug)]
pub enum Error {
    Custom(String),
    UnresolvedPrefix,
    MaxDiscriminant,
    InvalidData,
    Unimplemented,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Custom(s) => write!(f, "{}", s),
            Error::UnresolvedPrefix => write!(f, "Unresolved prefix"),
            Error::MaxDiscriminant => write!(f, "Discriminant exceeds maximum value"),
            Error::InvalidData => write!(f, "Invalid data"),
            Error::Unimplemented => write!(f, "Unimplemented"),
        }
    }
}

impl std::error::Error for Error {}

impl From<String> for Error {
    fn from(s: String) -> Self {
        Error::Custom(s)
    }
}

impl serde::ser::Error for Error {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Error::Custom(msg.to_string())
    }
}

impl serde::de::Error for Error {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Error::Custom(msg.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
