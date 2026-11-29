use std::string::FromUtf8Error;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum UtilReadError {
    #[error("IO Error")]
    IoError(#[from] std::io::Error),

    #[error("UTF-8 Parse Error")]
    Utf8ParseError(#[from] FromUtf8Error),

    #[error("Expected null terminator")]
    ExpectedNullTerminator,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseFileSizeError {
    #[error("Empty file size string")]
    Empty,

    #[error("Invalid file size suffix: {:?}", _0)]
    InvalidSuffix(String),

    #[error("Invalid file size number: {:?}", _0)]
    InvalidNumber(String),

    #[error("File size overflows u64: {:?}", _0)]
    Overflow(String),
}
