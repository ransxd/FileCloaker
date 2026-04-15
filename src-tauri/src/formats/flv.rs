use std::path::Path;

use rand::Rng;

use crate::config::AnonymizeConfig;
use crate::error::AnonymizeError;
use crate::formats::{AnonymizeReport, FileAnonymizer};

pub struct FlvAnonymizer;

impl FileAnonymizer for FlvAnonymizer {
    fn anonymize(path: &Path, config: &AnonymizeConfig) -> Result<AnonymizeReport, AnonymizeError> {
        let mut data = std::fs::read(path)?;
        let mut report = AnonymizeReport::new();

        if data.len() < 9 || &data[..3] != b"FLV" {
            return Err(AnonymizeError::FormatParsing {
                format: "FLV".into(),
                detail: "Invalid FLV header".into(),
            });
        }

        // Modify reserved bits in FLV header (byte 4, bits 3-7 are reserved)
        if config.modify_container_padding {
            let mut rng = rand::thread_rng();
            // Keep bits 0 (audio flag) and 2 (video flag), randomize reserved bits 1,3,4,5,6,7
            let flags = data[4];
            let audio_flag = flags & 0x04;
            let video_flag = flags & 0x01;
            let random_reserved = rng.gen::<u8>() & 0xFA; // bits 1,3,4,5,6,7
            data[4] = audio_flag | video_flag | random_reserved;
            report.add_modification("Randomized FLV header reserved bits");
        }

        if config.strip_metadata {
            // Find onMetaData script tag and randomize its content
            // Script tags have tag type 0x12, followed by data size (3 bytes),
            // timestamp (3+1 bytes), stream ID (3 bytes), then AMF data
            let _header_size = u32::from_be_bytes([0, 0, 0, data[5]]) as usize
                | ((data[6] as usize) << 16)
                | ((data[7] as usize) << 8)
                | (data[8] as usize);

            // Scan for onMetaData string in the file
            if let Some(pos) = find_bytes(&data, b"onMetaData") {
                // Find the tag header before onMetaData
                // Walk backwards to find tag type byte (0x12)
                let search_start = if pos > 20 { pos - 20 } else { 0 };
                for tag_start in (search_start..pos).rev() {
                    if data[tag_start] == 0x12 && tag_start + 11 <= data.len() {
                        // Found script tag, read its size
                        let tag_data_size = ((data[tag_start + 1] as usize) << 16)
                            | ((data[tag_start + 2] as usize) << 8)
                            | (data[tag_start + 3] as usize);

                        let tag_data_start = tag_start + 11;
                        let tag_data_end = (tag_data_start + tag_data_size).min(data.len());

                        // Randomize the AMF data (this will corrupt the metadata but
                        // the video/audio streams are in separate tags and unaffected)
                        let mut rng = rand::thread_rng();
                        for i in tag_data_start..tag_data_end {
                            data[i] = rng.gen();
                        }
                        report.add_modification("Randomized onMetaData script tag");
                        report.metadata_stripped = true;
                        break;
                    }
                }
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

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}
