#[derive(Debug)]
#[allow(unused)]
pub enum ParseError {
    NetworkError(String),
    InvalidResponse(String),
    MimeDetectionError,
    GenericError(String),
}

impl From<String> for ParseError {
    fn from(s: String) -> Self {
        ParseError::GenericError(s)
    }
}

impl From<reqwest::Error> for ParseError {
    fn from(e: reqwest::Error) -> Self {
        ParseError::NetworkError(e.to_string())
    }
}