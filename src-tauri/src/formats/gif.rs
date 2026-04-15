use std::path::Path;

use crate::config::AnonymizeConfig;
use crate::error::AnonymizeError;
use crate::formats::{AnonymizeReport, FileAnonymizer};

pub struct GifAnonymizer;

impl FileAnonymizer for GifAnonymizer {
    fn anonymize(path: &Path, config: &AnonymizeConfig) -> Result<AnonymizeReport, AnonymizeError> {
        let mut data = std::fs::read(path)?;
        let mut report = AnonymizeReport::new();

        if data.len() < 6 || &data[..3] != b"GIF" {
            return Err(AnonymizeError::FormatParsing {
                format: "GIF".into(),
                detail: "Invalid GIF header".into(),
            });
        }

        if config.strip_metadata {
            // Find and remove comment extension blocks (0x21 0xFE) and
            // application extension blocks with XMP data
            let mut new_data = Vec::with_capacity(data.len());

            // Copy header (6 bytes) + Logical Screen Descriptor (7 bytes)
            let header_size = 6 + 7;
            if data.len() < header_size {
                return Err(AnonymizeError::FormatParsing {
                    format: "GIF".into(),
                    detail: "File too short".into(),
                });
            }
            new_data.extend_from_slice(&data[..header_size]);
            let mut i = header_size;

            // Check for Global Color Table
            let gct_flag = (data[10] >> 7) & 1;
            if gct_flag == 1 {
                let gct_size = 3 * (1 << ((data[10] & 0x07) + 1));
                if i + gct_size > data.len() {
                    return Err(AnonymizeError::FormatParsing {
                        format: "GIF".into(),
                        detail: "Global Color Table extends beyond file".into(),
                    });
                }
                new_data.extend_from_slice(&data[i..i + gct_size]);
                i += gct_size;
            }

            let mut stripped_count = 0;
            while i < data.len() {
                if data[i] == 0x3B {
                    // Trailer
                    new_data.push(0x3B);
                    break;
                } else if data[i] == 0x21 && i + 1 < data.len() {
                    let label = data[i + 1];
                    if label == 0xFE {
                        // Comment Extension - skip it
                        i += 2;
                        while i < data.len() && data[i] != 0 {
                            let block_size = data[i] as usize;
                            i += 1 + block_size;
                        }
                        if i < data.len() {
                            i += 1; // skip block terminator
                        }
                        stripped_count += 1;
                        continue;
                    } else if label == 0xFF {
                        // Application Extension - check if XMP
                        let _start = i;
                        if i + 2 < data.len() {
                            let block_size = data[i + 2] as usize;
                            if i + 3 + block_size <= data.len() {
                                let app_id = &data[i + 3..i + 3 + block_size.min(11)];
                                if app_id.starts_with(b"XMP Data") {
                                    // Skip XMP application extension
                                    i += 2;
                                    while i < data.len() && data[i] != 0 {
                                        let bs = data[i] as usize;
                                        i += 1 + bs;
                                    }
                                    if i < data.len() {
                                        i += 1;
                                    }
                                    stripped_count += 1;
                                    continue;
                                }
                            }
                        }
                        // Keep other application extensions - copy block by block
                        new_data.push(data[i]); // 0x21
                        new_data.push(data[i + 1]); // 0xFF
                        i += 2;
                        while i < data.len() && data[i] != 0 {
                            let block_size = data[i] as usize;
                            new_data.extend_from_slice(&data[i..i + 1 + block_size]);
                            i += 1 + block_size;
                        }
                        if i < data.len() {
                            new_data.push(0); // block terminator
                            i += 1;
                        }
                        continue;
                    }
                    // Other extensions (Graphics Control, Plain Text) - copy as-is
                    new_data.push(data[i]);
                    new_data.push(data[i + 1]);
                    i += 2;
                    while i < data.len() && data[i] != 0 {
                        let block_size = data[i] as usize;
                        if i + 1 + block_size > data.len() {
                            break;
                        }
                        new_data.extend_from_slice(&data[i..i + 1 + block_size]);
                        i += 1 + block_size;
                    }
                    if i < data.len() {
                        new_data.push(0);
                        i += 1;
                    }
                } else if data[i] == 0x2C {
                    // Image Descriptor + image data - copy as-is
                    new_data.push(data[i]);
                    i += 1;
                    // Image descriptor is 9 bytes (including the 0x2C we already copied minus 1)
                    let desc_size = 8;
                    if i + desc_size > data.len() {
                        break;
                    }
                    new_data.extend_from_slice(&data[i..i + desc_size]);

                    // Check for Local Color Table
                    let packed = data[i + 7];
                    i += desc_size;
                    let lct_flag = (packed >> 7) & 1;
                    if lct_flag == 1 {
                        let lct_size = 3 * (1 << ((packed & 0x07) + 1));
                        if i + lct_size > data.len() {
                            break;
                        }
                        new_data.extend_from_slice(&data[i..i + lct_size]);
                        i += lct_size;
                    }

                    // LZW Minimum Code Size
                    if i < data.len() {
                        new_data.push(data[i]);
                        i += 1;
                    }

                    // Image data sub-blocks
                    while i < data.len() && data[i] != 0 {
                        let block_size = data[i] as usize;
                        if i + 1 + block_size > data.len() {
                            break;
                        }
                        new_data.extend_from_slice(&data[i..i + 1 + block_size]);
                        i += 1 + block_size;
                    }
                    if i < data.len() {
                        new_data.push(0); // block terminator
                        i += 1;
                    }
                } else {
                    // Unknown byte, copy
                    new_data.push(data[i]);
                    i += 1;
                }
            }

            if stripped_count > 0 {
                report.add_modification(format!("Stripped {} comment/XMP blocks", stripped_count));
                report.metadata_stripped = true;
            }

            data = new_data;
        }

        if config.modify_comment_fields {
            // Insert a comment extension before the trailer
            let random_comment = uuid::Uuid::new_v4().to_string();
            let comment_bytes = random_comment.as_bytes();

            // Find trailer position
            let trailer_pos = data.iter().rposition(|&b| b == 0x3B).unwrap_or(data.len());

            let mut comment_ext = Vec::new();
            comment_ext.push(0x21); // Extension introducer
            comment_ext.push(0xFE); // Comment label

            // Split comment into sub-blocks of max 255 bytes
            for chunk in comment_bytes.chunks(255) {
                comment_ext.push(chunk.len() as u8);
                comment_ext.extend_from_slice(chunk);
            }
            comment_ext.push(0x00); // Block terminator

            data.splice(trailer_pos..trailer_pos, comment_ext.iter().cloned());
            report.add_modification("Added random comment extension");
        }

        // Atomic write
        let parent = path.parent().unwrap_or(Path::new("."));
        let temp_path = parent.join(format!(
            ".tmp.{}.{}",
            uuid::Uuid::new_v4(),
            path.file_name().unwrap_or_default().to_string_lossy()
        ));
        std::fs::write(&temp_path, &data)?;
        std::fs::rename(&temp_path, path).map_err(|e| {
            let _ = std::fs::remove_file(&temp_path);
            e
        })?;

        Ok(report)
    }
}
