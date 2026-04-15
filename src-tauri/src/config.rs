use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnonymizeConfig {
    pub strip_metadata: bool,
    pub randomize_metadata: bool,
    pub append_trailing_bytes: bool,
    pub trailing_bytes_min: usize,
    pub trailing_bytes_max: usize,
    pub modify_container_padding: bool,
    pub randomize_timestamps: bool,
    pub modify_comment_fields: bool,
    pub verify_hash_change: bool,
}

impl Default for AnonymizeConfig {
    fn default() -> Self {
        Self {
            strip_metadata: true,
            randomize_metadata: false,
            append_trailing_bytes: true,
            trailing_bytes_min: 16,
            trailing_bytes_max: 64,
            modify_container_padding: true,
            randomize_timestamps: true,
            modify_comment_fields: true,
            verify_hash_change: true,
        }
    }
}
