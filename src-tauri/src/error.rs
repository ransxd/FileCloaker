use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
#[allow(dead_code)]
pub enum AnonymizeError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Unsupported format: {0}")]
    UnsupportedFormat(String),

    #[error("Format parsing error ({format}): {detail}")]
    FormatParsing { format: String, detail: String },

    #[error("Metadata operation error ({format}): {detail}")]
    MetadataOp { format: String, detail: String },

    #[error("Hash computation error: {0}")]
    HashComputation(String),

    #[error("File is locked: {0}")]
    FileLocked(PathBuf),

    #[error("Permission denied: {0}")]
    PermissionDenied(PathBuf),

    #[error("Insufficient disk space")]
    InsufficientDiskSpace,
}

impl Serialize for AnonymizeError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
