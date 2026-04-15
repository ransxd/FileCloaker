use std::path::Path;

use rand::Rng;

use crate::config::AnonymizeConfig;
use crate::error::AnonymizeError;
use crate::formats::{AnonymizeReport, FileAnonymizer};

pub struct AviAnonymizer;

impl FileAnonymizer for AviAnonymizer {
    fn anonymize(path: &Path, config: &AnonymizeConfig) -> Result<AnonymizeReport, AnonymizeError> {
        let mut data = std::fs::read(path)?;
        let mut report = AnonymizeReport::new();

        if data.len() < 12 || &data[..4] != b"RIFF" || &data[8..12] != b"AVI " {
            return Err(AnonymizeError::FormatParsing {
                format: "AVI".into(),
                detail: "Invalid AVI header".into(),
            });
        }

        if config.strip_metadata {
            // Find and randomize INFO list chunks
            let info_tags: &[&[u8]] = &[
                b"INAM", b"IART", b"ICMT", b"ISFT", b"ICRD", b"IGNR", b"IPRD", b"ISRC",
            ];

            for tag in info_tags {
                let mut search_pos = 12;
                while search_pos + 8 <= data.len() {
                    if let Some(pos) = find_fourcc(&data[search_pos..], tag) {
                        let abs_pos = search_pos + pos;
                        if abs_pos + 8 <= data.len() {
                            let chunk_size = u32::from_le_bytes([
                                data[abs_pos + 4],
                                data[abs_pos + 5],
                                data[abs_pos + 6],
                                data[abs_pos + 7],
                            ]) as usize;

                            let content_start = abs_pos + 8;
                            let content_end = (content_start + chunk_size).min(data.len());

                            let mut rng = rand::thread_rng();
                            for i in content_start..content_end {
                                data[i] = rng.gen_range(0x20..0x7F); // printable ASCII
                            }
                            report.add_modification(format!(
                                "Randomized {} chunk",
                                String::from_utf8_lossy(tag)
                            ));
                        }
                        search_pos = abs_pos + 8;
                    } else {
                        break;
                    }
                }
            }
            report.metadata_stripped = true;
        }

        if config.modify_container_padding {
            // Find and randomize JUNK chunks
            let mut search_pos = 12;
            let mut junk_count = 0;
            while search_pos + 8 <= data.len() {
                if &data[search_pos..search_pos + 4] == b"JUNK" {
                    let chunk_size = u32::from_le_bytes([
                        data[search_pos + 4],
                        data[search_pos + 5],
                        data[search_pos + 6],
                        data[search_pos + 7],
                    ]) as usize;

                    let content_start = search_pos + 8;
                    let content_end = (content_start + chunk_size).min(data.len());

                    let mut rng = rand::thread_rng();
                    for i in content_start..content_end {
                        data[i] = rng.gen();
                    }
                    junk_count += 1;
                    search_pos = content_end + (chunk_size % 2); // RIFF 2-byte alignment
                } else {
                    search_pos += 1;
                }
            }
            if junk_count > 0 {
                report.add_modification(format!("Randomized {} JUNK chunks", junk_count));
            }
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

fn find_fourcc(haystack: &[u8], fourcc: &[u8]) -> Option<usize> {
    haystack
        .windows(4)
        .position(|w| w == fourcc)
}
