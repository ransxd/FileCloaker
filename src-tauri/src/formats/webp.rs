use std::path::Path;

use crate::config::AnonymizeConfig;
use crate::error::AnonymizeError;
use crate::formats::{AnonymizeReport, FileAnonymizer};

pub struct WebPAnonymizer;

impl FileAnonymizer for WebPAnonymizer {
    fn anonymize(path: &Path, config: &AnonymizeConfig) -> Result<AnonymizeReport, AnonymizeError> {
        let data = std::fs::read(path)?;
        let mut report = AnonymizeReport::new();

        if data.len() < 12 || &data[..4] != b"RIFF" || &data[8..12] != b"WEBP" {
            return Err(AnonymizeError::FormatParsing {
                format: "WebP".into(),
                detail: "Invalid WebP header".into(),
            });
        }

        let mut output = data.clone();
        let mut offset = 12;

        // Parse RIFF sub-chunks and identify metadata chunks to zero out
        let mut chunks_to_strip: Vec<(usize, usize)> = Vec::new(); // (offset, size) of chunks to remove

        while offset + 8 <= output.len() {
            let fourcc = &output[offset..offset + 4];
            let chunk_size = u32::from_le_bytes([
                output[offset + 4],
                output[offset + 5],
                output[offset + 6],
                output[offset + 7],
            ]) as usize;

            let chunk_total = 8 + chunk_size + (chunk_size % 2); // RIFF chunks are 2-byte aligned

            if config.strip_metadata {
                if fourcc == b"EXIF" || fourcc == b"XMP " || fourcc == b"ICCP" {
                    chunks_to_strip.push((offset, chunk_total.min(output.len() - offset)));
                    report.add_modification(format!(
                        "Marked {} chunk for removal",
                        String::from_utf8_lossy(fourcc)
                    ));
                    report.metadata_stripped = true;
                }
            }

            offset += chunk_total;
        }

        // Remove chunks in reverse order to preserve offsets
        for (chunk_offset, chunk_size) in chunks_to_strip.into_iter().rev() {
            if chunk_offset + chunk_size <= output.len() {
                output.drain(chunk_offset..chunk_offset + chunk_size);
            }
        }

        // Update RIFF file size (bytes 4-7)
        let new_riff_size = (output.len() - 8) as u32;
        output[4..8].copy_from_slice(&new_riff_size.to_le_bytes());

        if config.modify_comment_fields {
            // Add a random EXIF chunk with minimal data (just a random UUID as comment)
            let random_data = uuid::Uuid::new_v4().as_bytes().to_vec();
            let mut new_chunk = Vec::new();
            new_chunk.extend_from_slice(b"EXIF");
            new_chunk.extend_from_slice(&(random_data.len() as u32).to_le_bytes());
            new_chunk.extend_from_slice(&random_data);
            if random_data.len() % 2 != 0 {
                new_chunk.push(0); // padding
            }

            // Insert before end
            output.extend_from_slice(&new_chunk);

            // Update RIFF size again
            let new_riff_size = (output.len() - 8) as u32;
            output[4..8].copy_from_slice(&new_riff_size.to_le_bytes());
            report.add_modification("Added random EXIF chunk");
        }

        // Atomic write
        let parent = path.parent().unwrap_or(Path::new("."));
        let temp_path = parent.join(format!(
            ".tmp.{}.{}",
            uuid::Uuid::new_v4(),
            path.file_name().unwrap_or_default().to_string_lossy()
        ));
        std::fs::write(&temp_path, &output)?;
        std::fs::rename(&temp_path, path).map_err(|e| {
            let _ = std::fs::remove_file(&temp_path);
            e
        })?;

        Ok(report)
    }
}
