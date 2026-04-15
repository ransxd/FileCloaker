use std::path::Path;

use bytes::Bytes;
use img_parts::png::{Png, PngChunk};

use crate::config::AnonymizeConfig;
use crate::error::AnonymizeError;
use crate::formats::{AnonymizeReport, FileAnonymizer};

pub struct PngAnonymizer;

// Critical chunks that must NOT be modified
#[allow(dead_code)]
fn is_critical_chunk(chunk_kind: &[u8; 4]) -> bool {
    matches!(chunk_kind, b"IHDR" | b"PLTE" | b"IDAT" | b"IEND")
}

// Ancillary chunks safe to strip for anonymization
fn is_metadata_chunk(chunk_kind: &[u8; 4]) -> bool {
    matches!(
        chunk_kind,
        b"tEXt" | b"zTXt" | b"iTXt" | b"eXIf" | b"iCCP" | b"tIME"
            | b"sRGB" | b"gAMA" | b"cHRM" | b"sBIT" | b"hIST" | b"sPLT"
    )
}

impl FileAnonymizer for PngAnonymizer {
    fn anonymize(path: &Path, config: &AnonymizeConfig) -> Result<AnonymizeReport, AnonymizeError> {
        let data = std::fs::read(path)?;
        let mut report = AnonymizeReport::new();

        let mut png = Png::from_bytes(data.into()).map_err(|e| AnonymizeError::FormatParsing {
            format: "PNG".into(),
            detail: e.to_string(),
        })?;

        if config.strip_metadata {
            let chunks = png.chunks_mut();
            let before = chunks.len();
            chunks.retain(|c| {
                let ct = c.kind();
                !is_metadata_chunk(&ct)
            });
            let removed = before - chunks.len();
            if removed > 0 {
                report.add_modification(format!("Stripped {} metadata chunks", removed));
                report.metadata_stripped = true;
            }
        }

        if config.modify_comment_fields {
            // Add a random tEXt chunk
            let random_text = format!("id:{}", uuid::Uuid::new_v4());
            let keyword = b"Comment\x00";
            let mut text_data = Vec::with_capacity(keyword.len() + random_text.len());
            text_data.extend_from_slice(keyword);
            text_data.extend_from_slice(random_text.as_bytes());

            let text_chunk = PngChunk::new(
                *b"tEXt",
                Bytes::from(text_data),
            );

            // Insert before IEND (last chunk)
            let chunks = png.chunks_mut();
            let iend_pos = chunks.len().saturating_sub(1);
            chunks.insert(iend_pos, text_chunk);
            report.add_modification("Added random tEXt comment chunk");
        }

        // Encode PNG
        let mut output = Vec::new();
        png.encoder()
            .write_to(&mut output)
            .map_err(|e| AnonymizeError::FormatParsing {
                format: "PNG".into(),
                detail: e.to_string(),
            })?;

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
