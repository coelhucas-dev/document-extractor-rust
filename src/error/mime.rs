use crate::error::parse::ParseError;

#[derive(Debug)]
pub struct MimeDetectionError;

impl std::fmt::Display for MimeDetectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Failed to detect MIME type of the file")
    }
}

impl std::error::Error for MimeDetectionError {}

impl From<MimeDetectionError> for ParseError {
    fn from(_: MimeDetectionError) -> Self {
        ParseError::MimeDetectionError
    }
}
