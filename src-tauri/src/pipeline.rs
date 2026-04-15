use std::path::Path;

use crate::config::AnonymizeConfig;
use crate::formats::{self, AnonymizeReport, FileFormat};
use crate::hash::{self, FileHashes};
use crate::timestamp;
use crate::trailing_bytes;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessResult {
    pub path: String,
    pub format: Option<FileFormat>,
    pub success: bool,
    pub error: Option<String>,
    pub report: Option<AnonymizeReport>,
    pub before_hashes: Option<FileHashes>,
    pub after_hashes: Option<FileHashes>,
}

pub fn process_file(path: &Path, config: &AnonymizeConfig) -> ProcessResult {
    let path_str = path.to_string_lossy().to_string();

    // Step 1: Read header for format detection
    let header = match std::fs::read(path) {
        Ok(data) => data,
        Err(e) => {
            return ProcessResult {
                path: path_str,
                format: None,
                success: false,
                error: Some(format!("Failed to read file: {}", e)),
                report: None,
                before_hashes: None,
                after_hashes: None,
            };
        }
    };

    let header_bytes = &header[..header.len().min(4096)];

    // Step 2: Detect format
    let format = match formats::detect_format(header_bytes) {
        Some(f) => f,
        None => {
            return ProcessResult {
                path: path_str,
                format: None,
                success: false,
                error: Some("Unsupported or unrecognized file format".into()),
                report: None,
                before_hashes: None,
                after_hashes: None,
            };
        }
    };

    drop(header); // Free memory before processing

    // Step 3: Compute before hashes
    let before_hashes = if config.verify_hash_change {
        match hash::compute_hashes(path) {
            Ok(h) => Some(h),
            Err(e) => {
                return ProcessResult {
                    path: path_str,
                    format: Some(format),
                    success: false,
                    error: Some(format!("Failed to compute hashes: {}", e)),
                    report: None,
                    before_hashes: None,
                    after_hashes: None,
                };
            }
        }
    } else {
        None
    };

    // Step 4: Apply format-specific anonymization
    let mut report = match formats::anonymize_file(path, &format, config) {
        Ok(r) => r,
        Err(e) => {
            return ProcessResult {
                path: path_str,
                format: Some(format),
                success: false,
                error: Some(format!("Anonymization failed: {}", e)),
                report: None,
                before_hashes,
                after_hashes: None,
            };
        }
    };

    // Step 5: Append trailing bytes (if format supports it)
    if config.append_trailing_bytes {
        // Check if format supports trailing bytes
        let supports = match format {
            FileFormat::Ts => false, // TS uses null packets instead
            _ => true,
        };

        if supports {
            match trailing_bytes::append_trailing_bytes(
                path,
                config.trailing_bytes_min,
                config.trailing_bytes_max,
            ) {
                Ok(count) => {
                    report.trailing_bytes_added = count;
                    report.add_modification(format!("Appended {} random trailing bytes", count));
                }
                Err(e) => {
                    report.add_modification(format!("Warning: Failed to append trailing bytes: {}", e));
                }
            }
        }
    }

    // Step 6: Randomize filesystem timestamps
    if config.randomize_timestamps {
        match timestamp::randomize_timestamps(path) {
            Ok(()) => {
                report.add_modification("Randomized file timestamps");
            }
            Err(e) => {
                report.add_modification(format!("Warning: Failed to randomize timestamps: {}", e));
            }
        }
    }

    // Step 7: Compute after hashes
    let after_hashes = if config.verify_hash_change {
        match hash::compute_hashes(path) {
            Ok(h) => Some(h),
            Err(e) => {
                report.add_modification(format!("Warning: Failed to compute after-hashes: {}", e));
                None
            }
        }
    } else {
        None
    };

    // Step 8: Verify hash change
    if let (Some(ref before), Some(ref after)) = (&before_hashes, &after_hashes) {
        if before == after {
            return ProcessResult {
                path: path_str,
                format: Some(format),
                success: false,
                error: Some("Hash did not change after anonymization!".into()),
                report: Some(report),
                before_hashes,
                after_hashes,
            };
        }
    }

    ProcessResult {
        path: path_str,
        format: Some(format),
        success: true,
        error: None,
        report: Some(report),
        before_hashes,
        after_hashes,
    }
}

pub fn process_files(paths: &[&Path], config: &AnonymizeConfig) -> Vec<ProcessResult> {
    use rayon::prelude::*;

    paths
        .par_iter()
        .map(|path| process_file(path, config))
        .collect()
}
