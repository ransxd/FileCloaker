use std::path::Path;

use rand::Rng;

use crate::config::AnonymizeConfig;
use crate::error::AnonymizeError;
use crate::formats::{AnonymizeReport, FileAnonymizer};

pub struct HeicAnonymizer;

/// Parse ISOBMFF boxes and modify metadata without touching media data.
/// HEIC uses ISOBMFF (same as MP4).
impl FileAnonymizer for HeicAnonymizer {
    fn anonymize(path: &Path, config: &AnonymizeConfig) -> Result<AnonymizeReport, AnonymizeError> {
        let mut data = std::fs::read(path)?;
        let mut report = AnonymizeReport::new();

        if data.len() < 12 || &data[4..8] != b"ftyp" {
            return Err(AnonymizeError::FormatParsing {
                format: "HEIC".into(),
                detail: "Invalid ISOBMFF header".into(),
            });
        }

        if config.strip_metadata || config.modify_container_padding {
            let modifications = modify_isobmff_boxes(&mut data, config)?;
            for m in modifications {
                report.add_modification(m);
            }
            report.metadata_stripped = config.strip_metadata;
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

/// Shared ISOBMFF box modification logic (used by both HEIC and MP4)
pub fn modify_isobmff_boxes(
    data: &mut Vec<u8>,
    config: &AnonymizeConfig,
) -> Result<Vec<String>, AnonymizeError> {
    let mut modifications = Vec::new();
    let mut offset = 0;

    while offset + 8 <= data.len() {
        let box_size = u32::from_be_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ]) as usize;

        let mut box_type = [0u8; 4];
        box_type.copy_from_slice(&data[offset + 4..offset + 8]);

        // Handle box_size == 0 (box extends to EOF) and box_size == 1 (extended size)
        let actual_size = if box_size == 0 {
            data.len() - offset
        } else if box_size == 1 && offset + 16 <= data.len() {
            u64::from_be_bytes([
                data[offset + 8],
                data[offset + 9],
                data[offset + 10],
                data[offset + 11],
                data[offset + 12],
                data[offset + 13],
                data[offset + 14],
                data[offset + 15],
            ]) as usize
        } else if box_size < 8 {
            break; // invalid
        } else {
            box_size
        };

        if actual_size == 0 || offset + actual_size > data.len() {
            break;
        }

        let box_type_str = String::from_utf8_lossy(&box_type).to_string();

        if config.strip_metadata {
            // Zero out metadata in 'udta' (user data) boxes
            if &box_type == b"udta" || &box_type == b"uuid" {
                let mut rng = rand::thread_rng();
                // Fill box content with random data (keep type and size)
                let content_start = offset + 8;
                let content_end = offset + actual_size;
                for i in content_start..content_end.min(data.len()) {
                    data[i] = rng.gen();
                }
                modifications.push(format!("Randomized '{}' box content", box_type_str));
            }

            // Modify timestamps in 'mvhd' (movie header)
            if &box_type == b"mvhd" && actual_size >= 20 {
                let mut rng = rand::thread_rng();
                let version = data[offset + 8];
                let ts_offset = if version == 0 {
                    offset + 12 // 4-byte timestamps
                } else {
                    offset + 12 // 8-byte timestamps for version 1
                };

                // Randomize creation_time and modification_time
                if version == 0 && ts_offset + 8 <= data.len() {
                    let random_time: u32 = rng.gen();
                    data[ts_offset..ts_offset + 4].copy_from_slice(&random_time.to_be_bytes());
                    let random_time: u32 = rng.gen();
                    data[ts_offset + 4..ts_offset + 8]
                        .copy_from_slice(&random_time.to_be_bytes());
                    modifications.push("Randomized mvhd timestamps".into());
                }
            }

            // Modify 'tkhd' (track header) timestamps
            if &box_type == b"tkhd" && actual_size >= 20 {
                let mut rng = rand::thread_rng();
                let version = data[offset + 8];
                if version == 0 {
                    let ts_offset = offset + 12;
                    if ts_offset + 8 <= data.len() {
                        let random_time: u32 = rng.gen();
                        data[ts_offset..ts_offset + 4]
                            .copy_from_slice(&random_time.to_be_bytes());
                        let random_time: u32 = rng.gen();
                        data[ts_offset + 4..ts_offset + 8]
                            .copy_from_slice(&random_time.to_be_bytes());
                    }
                }
            }

            // Modify 'mdhd' (media header) timestamps
            if &box_type == b"mdhd" && actual_size >= 20 {
                let mut rng = rand::thread_rng();
                let version = data[offset + 8];
                if version == 0 {
                    let ts_offset = offset + 12;
                    if ts_offset + 8 <= data.len() {
                        let random_time: u32 = rng.gen();
                        data[ts_offset..ts_offset + 4]
                            .copy_from_slice(&random_time.to_be_bytes());
                        let random_time: u32 = rng.gen();
                        data[ts_offset + 4..ts_offset + 8]
                            .copy_from_slice(&random_time.to_be_bytes());
                    }
                }
            }
        }

        // Randomize content of 'free' boxes
        if config.modify_container_padding && &box_type == b"free" {
            let mut rng = rand::thread_rng();
            let content_start = offset + 8;
            let content_end = offset + actual_size;
            for i in content_start..content_end.min(data.len()) {
                data[i] = rng.gen();
            }
            modifications.push("Randomized 'free' box padding".into());
        }

        // Container boxes that contain sub-boxes - recurse into them
        if matches!(&box_type, b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl" | b"meta") {
            let header_size = if &box_type == b"meta" { 12 } else { 8 };
            let inner_start = offset + header_size;
            let inner_end = offset + actual_size;
            if inner_start < inner_end {
                // Process sub-boxes inline (they're within the same data buffer)
                // The outer loop will naturally handle them since we only advance
                // by individual box sizes. But for container boxes we need to
                // step into them rather than skip.
                offset += header_size;
                continue;
            }
        }

        offset += actual_size;
    }

    // Add a new 'free' box at the end with random content
    if config.modify_container_padding {
        let mut rng = rand::thread_rng();
        let free_size = rng.gen_range(32..128);
        let total_size = (8 + free_size) as u32;
        let mut free_box = Vec::with_capacity(total_size as usize);
        free_box.extend_from_slice(&total_size.to_be_bytes());
        free_box.extend_from_slice(b"free");
        let mut random_content = vec![0u8; free_size];
        rng.fill(&mut random_content[..]);
        free_box.extend_from_slice(&random_content);
        data.extend_from_slice(&free_box);
        modifications.push(format!("Appended random 'free' box ({} bytes)", total_size));
    }

    Ok(modifications)
}
