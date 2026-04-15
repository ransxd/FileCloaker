use std::path::Path;

use rand::Rng;

use crate::config::AnonymizeConfig;
use crate::error::AnonymizeError;
use crate::formats::{AnonymizeReport, FileAnonymizer};

pub struct MkvAnonymizer;

impl FileAnonymizer for MkvAnonymizer {
    fn anonymize(path: &Path, config: &AnonymizeConfig) -> Result<AnonymizeReport, AnonymizeError> {
        let mut data = std::fs::read(path)?;
        let mut report = AnonymizeReport::new();

        if data.len() < 4 || data[..4] != [0x1A, 0x45, 0xDF, 0xA3] {
            return Err(AnonymizeError::FormatParsing {
                format: "MKV".into(),
                detail: "Invalid EBML header".into(),
            });
        }

        if config.strip_metadata {
            // Find and modify Segment Info elements
            // MKV uses EBML encoding: Element ID (variable) + Size (variable) + Data

            // Search for known metadata patterns and zero them out
            let patterns_to_zero: &[(&[u8], &str)] = &[
                (b"MuxingApp", "MuxingApp"),
                (b"WritingApp", "WritingApp"),
                (b"mkvmerge", "mkvmerge identifier"),
                (b"Lavf", "Lavf identifier"),
                (b"FFmpeg", "FFmpeg identifier"),
                (b"HandBrake", "HandBrake identifier"),
            ];

            let mut zeroed_count = 0;
            for (pattern, _name) in patterns_to_zero {
                let pattern_len = pattern.len();
                let mut search_pos = 0;
                while search_pos + pattern_len <= data.len() {
                    if let Some(pos) = find_bytes(&data[search_pos..], pattern) {
                        let abs_pos = search_pos + pos;
                        // Randomize the matched bytes
                        let mut rng = rand::thread_rng();
                        for i in abs_pos..abs_pos + pattern_len {
                            data[i] = rng.gen_range(0x41..0x5B); // Replace with random uppercase letters
                        }
                        zeroed_count += 1;
                        search_pos = abs_pos + pattern_len;
                    } else {
                        break;
                    }
                }
            }

            // Find and randomize SegmentUID (16 bytes after the SegmentUID element ID 0x73A4)
            let segment_uid_id: &[u8] = &[0x73, 0xA4];
            let mut search_pos = 0;
            while search_pos + 2 <= data.len() {
                if let Some(pos) = find_bytes(&data[search_pos..], segment_uid_id) {
                    let abs_pos = search_pos + pos;
                    // After element ID, there's a size byte, then the 16-byte UID
                    if abs_pos + 2 + 1 + 16 <= data.len() {
                        let size_byte = data[abs_pos + 2];
                        if size_byte == 0x90 || size_byte == 0x10 {
                            // 16 bytes
                            let uid_start = abs_pos + 3;
                            let mut rng = rand::thread_rng();
                            for i in uid_start..uid_start + 16 {
                                data[i] = rng.gen();
                            }
                            report.add_modification("Randomized SegmentUID");
                        }
                    }
                    search_pos = abs_pos + 2;
                } else {
                    break;
                }
            }

            // Find and randomize DateUTC (element ID 0x4461, 8 bytes)
            let date_utc_id: &[u8] = &[0x44, 0x61];
            search_pos = 0;
            while search_pos + 2 <= data.len() {
                if let Some(pos) = find_bytes(&data[search_pos..], date_utc_id) {
                    let abs_pos = search_pos + pos;
                    if abs_pos + 2 + 1 + 8 <= data.len() {
                        let size_byte = data[abs_pos + 2];
                        if size_byte == 0x88 || size_byte == 0x08 {
                            let date_start = abs_pos + 3;
                            let mut rng = rand::thread_rng();
                            for i in date_start..date_start + 8 {
                                data[i] = rng.gen();
                            }
                            report.add_modification("Randomized DateUTC");
                        }
                    }
                    search_pos = abs_pos + 2;
                } else {
                    break;
                }
            }

            if zeroed_count > 0 {
                report.add_modification(format!(
                    "Randomized {} metadata string occurrences",
                    zeroed_count
                ));
                report.metadata_stripped = true;
            }
        }

        if config.modify_container_padding {
            // Find existing Void elements and randomize their content
            let mut search_pos = 0;
            let mut void_count = 0;
            while search_pos + 1 < data.len() {
                if data[search_pos] == 0xEC {
                    // Void element
                    let size_pos = search_pos + 1;
                    if size_pos < data.len() {
                        let (size, size_len) = read_ebml_size(&data[size_pos..]);
                        if size > 0 && size_pos + size_len + size <= data.len() {
                            let content_start = size_pos + size_len;
                            let mut rng = rand::thread_rng();
                            for i in content_start..content_start + size {
                                data[i] = rng.gen();
                            }
                            void_count += 1;
                            search_pos = content_start + size;
                            continue;
                        }
                    }
                }
                search_pos += 1;
            }

            if void_count > 0 {
                report.add_modification(format!("Randomized {} Void elements", void_count));
            }

            // Append a Void element at the end
            let mut rng = rand::thread_rng();
            let void_size = rng.gen_range(32..128);
            let mut void_element = Vec::new();
            void_element.push(0xEC); // Void element ID
            // Encode size in EBML VINT format
            if void_size < 127 {
                void_element.push(0x80 | void_size as u8);
            } else {
                void_element.push(0x40 | ((void_size >> 8) & 0x3F) as u8);
                void_element.push((void_size & 0xFF) as u8);
            }
            let mut content = vec![0u8; void_size];
            rng.fill(&mut content[..]);
            void_element.extend_from_slice(&content);
            data.extend_from_slice(&void_element);
            report.add_modification(format!("Appended Void element ({} bytes)", void_size));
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

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|w| w == needle)
}

fn read_ebml_size(data: &[u8]) -> (usize, usize) {
    if data.is_empty() {
        return (0, 0);
    }
    let first = data[0];
    if first & 0x80 != 0 {
        ((first & 0x7F) as usize, 1)
    } else if first & 0x40 != 0 && data.len() >= 2 {
        (((first as usize & 0x3F) << 8) | data[1] as usize, 2)
    } else if first & 0x20 != 0 && data.len() >= 3 {
        (
            ((first as usize & 0x1F) << 16)
                | (data[1] as usize) << 8
                | data[2] as usize,
            3,
        )
    } else if first & 0x10 != 0 && data.len() >= 4 {
        (
            ((first as usize & 0x0F) << 24)
                | (data[1] as usize) << 16
                | (data[2] as usize) << 8
                | data[3] as usize,
            4,
        )
    } else {
        (0, 1) // fallback
    }
}
