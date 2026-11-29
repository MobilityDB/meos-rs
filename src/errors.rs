use std::fmt;

/// The error of reading a value from a text, an MF-JSON or a WKB that MEOS can't read: the
/// message MEOS raised for it, such as `Missing delimeter character '@': garbage` for
/// `"garbage".parse::<TFloat>()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    message: String,
}

impl ParseError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ParseError {}
