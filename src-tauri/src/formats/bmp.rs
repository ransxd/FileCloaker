use std::path::Path;

use rand::Rng;

use crate::config::AnonymizeConfig;
use crate::error::AnonymizeError;
use crate::formats::{AnonymizeReport, FileAnonymizer};

pub struct BmpAnonymizer;

impl FileAnonymizer for BmpAnonymizer {
    fn anonymize(path: &Path, _config: &AnonymizeConfig) -> Result<AnonymizeReport, AnonymizeError> {
        let mut data = std::fs::read(path)?;
        let mut report = AnonymizeReport::new();

        if data.len() < 14 || &data[..2] != b"BM" {
            return Err(AnonymizeError::FormatParsing {
                format: "BMP".into(),
                detail: "Invalid BMP header".into(),
            });
        }

        // Modify reserved bytes at offset 6-9 (typically zero, ignored by parsers)
        if data.len() >= 10 {
            let mut rng = rand::thread_rng();
            data[6] = rng.gen();
            data[7] = rng.gen();
            data[8] = rng.gen();
            data[9] = rng.gen();
            report.add_modification("Randomized reserved header bytes (offset 6-9)");
            report.bytes_changed += 4;
        }

        // Read pixel data offset from header
        if data.len() >= 14 {
            let pixel_offset = u32::from_le_bytes([data[10], data[11], data[12], data[13]]) as usize;

            // If there's a gap between header end and pixel data, fill with random data
            let dib_header_size = if data.len() >= 18 {
                u32::from_le_bytes([data[14], data[15], data[16], data[17]]) as usize
            } else {
                0
            };

            let header_end = 14 + dib_header_size;
            if pixel_offset > header_end && pixel_offset <= data.len() {
                let mut rng = rand::thread_rng();
                for i in header_end..pixel_offset {
                    data[i] = rng.gen();
                }
                report.add_modification(format!(
                    "Randomized gap between header and pixel data ({} bytes)",
                    pixel_offset - header_end
                ));
                report.bytes_changed += pixel_offset - header_end;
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
