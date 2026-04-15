use std::path::Path;

use rand::Rng;

use crate::config::AnonymizeConfig;
use crate::error::AnonymizeError;
use crate::formats::{AnonymizeReport, FileAnonymizer};

pub struct WmvAnonymizer;

// ASF GUIDs (in mixed-endian format as stored in files)
const ASF_HEADER_GUID: [u8; 16] = [
    0x30, 0x26, 0xB2, 0x75, 0x8E, 0x66, 0xCF, 0x11, 0xA6, 0xD9, 0x00, 0xAA, 0x00, 0x62, 0xCE,
    0x6C,
];
const CONTENT_DESC_GUID: [u8; 16] = [
    0x33, 0x26, 0xB2, 0x75, 0x8E, 0x66, 0xCF, 0x11, 0xA6, 0xD9, 0x00, 0xAA, 0x00, 0x62, 0xCE,
    0x6C,
];
const EXT_CONTENT_DESC_GUID: [u8; 16] = [
    0x40, 0xA4, 0xD0, 0xD2, 0x07, 0xE3, 0xD2, 0x11, 0x97, 0xF0, 0x00, 0xA0, 0xC9, 0x5E, 0xA8,
    0x50,
];
const FILE_PROPS_GUID: [u8; 16] = [
    0xA1, 0xDC, 0xAB, 0x8C, 0x47, 0xA9, 0xCF, 0x11, 0x8E, 0xE4, 0x00, 0xC0, 0x0C, 0x20, 0x53,
    0x65,
];
const PADDING_GUID: [u8; 16] = [
    0x74, 0xD4, 0x06, 0x18, 0xDF, 0xCA, 0x09, 0x45, 0xA4, 0xBA, 0x9A, 0xAB, 0xCB, 0x96, 0xAA,
    0xE8,
];

impl FileAnonymizer for WmvAnonymizer {
    fn anonymize(path: &Path, config: &AnonymizeConfig) -> Result<AnonymizeReport, AnonymizeError> {
        let mut data = std::fs::read(path)?;
        let mut report = AnonymizeReport::new();

        if data.len() < 30 || data[..16] != ASF_HEADER_GUID {
            return Err(AnonymizeError::FormatParsing {
                format: "WMV/ASF".into(),
                detail: "Invalid ASF header".into(),
            });
        }

        // Parse ASF header object
        let header_size = u64::from_le_bytes([
            data[16], data[17], data[18], data[19], data[20], data[21], data[22], data[23],
        ]) as usize;

        let _num_objects = u32::from_le_bytes([data[24], data[25], data[26], data[27]]) as usize;

        // Parse sub-objects within the header
        let mut offset = 30; // After header GUID + size + num_objects + reserved
        let header_end = header_size.min(data.len());

        while offset + 24 <= header_end {
            let mut obj_guid = [0u8; 16];
            obj_guid.copy_from_slice(&data[offset..offset + 16]);
            let obj_size = u64::from_le_bytes([
                data[offset + 16],
                data[offset + 17],
                data[offset + 18],
                data[offset + 19],
                data[offset + 20],
                data[offset + 21],
                data[offset + 22],
                data[offset + 23],
            ]) as usize;

            if obj_size < 24 || offset + obj_size > data.len() {
                break;
            }

            if config.strip_metadata {
                // Randomize Content Description Object
                if obj_guid == CONTENT_DESC_GUID {
                    let content_start = offset + 24;
                    let content_end = offset + obj_size;
                    let mut rng = rand::thread_rng();
                    // Zero out the descriptor lengths and data
                    // Structure: 5 x u16 lengths, then 5 x string data
                    if content_start + 10 <= data.len() {
                        // Set all 5 lengths to 0
                        for i in 0..5 {
                            data[content_start + i * 2] = 0;
                            data[content_start + i * 2 + 1] = 0;
                        }
                        // Randomize remaining data in the object
                        for i in (content_start + 10)..content_end.min(data.len()) {
                            data[i] = rng.gen();
                        }
                    }
                    report.add_modification("Zeroed Content Description Object");
                    report.metadata_stripped = true;
                }

                // Randomize Extended Content Description Object
                if obj_guid == EXT_CONTENT_DESC_GUID {
                    let content_start = offset + 24;
                    let content_end = offset + obj_size;
                    let mut rng = rand::thread_rng();
                    // Set descriptor count to 0 and randomize rest
                    if content_start + 2 <= data.len() {
                        data[content_start] = 0;
                        data[content_start + 1] = 0;
                    }
                    for i in (content_start + 2)..content_end.min(data.len()) {
                        data[i] = rng.gen();
                    }
                    report.add_modification("Zeroed Extended Content Description");
                }

                // Randomize creation date in File Properties Object
                if obj_guid == FILE_PROPS_GUID {
                    // Creation date is at offset 24+16+8 = 48 from object start (8 bytes, FILETIME)
                    let date_offset = offset + 48;
                    if date_offset + 8 <= data.len() {
                        let mut rng = rand::thread_rng();
                        for i in date_offset..date_offset + 8 {
                            data[i] = rng.gen();
                        }
                        report.add_modification("Randomized File Properties creation date");
                    }
                }
            }

            if config.modify_container_padding {
                // Randomize Padding Object content
                if obj_guid == PADDING_GUID {
                    let content_start = offset + 24;
                    let content_end = offset + obj_size;
                    let mut rng = rand::thread_rng();
                    for i in content_start..content_end.min(data.len()) {
                        data[i] = rng.gen();
                    }
                    report.add_modification("Randomized Padding Object");
                }
            }

            offset += obj_size;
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
