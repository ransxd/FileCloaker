use std::path::Path;

use bytes::Bytes;
use img_parts::jpeg::{Jpeg, JpegSegment};

use crate::config::AnonymizeConfig;
use crate::error::AnonymizeError;
use crate::formats::{AnonymizeReport, FileAnonymizer};

pub struct JpegAnonymizer;

// JPEG marker constants
const MARKER_COM: u8 = 0xFE;
const _MARKER_APP0: u8 = 0xE0;
const MARKER_APP1: u8 = 0xE1;
const MARKER_APP2: u8 = 0xE2;
const MARKER_APP13: u8 = 0xED;

fn is_exif_segment(seg: &JpegSegment) -> bool {
    if seg.marker() != MARKER_APP1 {
        return false;
    }
    let data = seg.contents();
    data.len() >= 6 && &data[..6] == b"Exif\x00\x00"
}

fn is_xmp_segment(seg: &JpegSegment) -> bool {
    if seg.marker() != MARKER_APP1 {
        return false;
    }
    let data = seg.contents();
    let xmp_ns = b"http://ns.adobe.com/xap/1.0/";
    data.len() > xmp_ns.len() && data[..xmp_ns.len()] == xmp_ns[..]
}

fn is_icc_segment(seg: &JpegSegment) -> bool {
    if seg.marker() != MARKER_APP2 {
        return false;
    }
    let data = seg.contents();
    data.len() >= 14 && &data[..12] == b"ICC_PROFILE\x00"
}

fn is_iptc_segment(seg: &JpegSegment) -> bool {
    if seg.marker() != MARKER_APP13 {
        return false;
    }
    let data = seg.contents();
    data.len() >= 14 && &data[..14] == b"Photoshop 3.0\x00"
}

impl FileAnonymizer for JpegAnonymizer {
    fn anonymize(path: &Path, config: &AnonymizeConfig) -> Result<AnonymizeReport, AnonymizeError> {
        let data = std::fs::read(path)?;
        let mut report = AnonymizeReport::new();

        let mut jpeg = Jpeg::from_bytes(data.into()).map_err(|e| AnonymizeError::FormatParsing {
            format: "JPEG".into(),
            detail: e.to_string(),
        })?;

        let original_len = jpeg.len();

        if config.strip_metadata {
            let segments = jpeg.segments_mut();

            // Remove EXIF
            let before = segments.len();
            segments.retain(|s| !is_exif_segment(s));
            if segments.len() < before {
                report.add_modification("Stripped EXIF data (APP1)");
                report.metadata_stripped = true;
            }

            // Remove XMP
            let before = segments.len();
            segments.retain(|s| !is_xmp_segment(s));
            if segments.len() < before {
                report.add_modification("Stripped XMP data (APP1)");
            }

            // Remove ICC profile
            let before = segments.len();
            segments.retain(|s| !is_icc_segment(s));
            if segments.len() < before {
                report.add_modification("Stripped ICC profile (APP2)");
            }

            // Remove IPTC/Photoshop data
            let before = segments.len();
            segments.retain(|s| !is_iptc_segment(s));
            if segments.len() < before {
                report.add_modification("Stripped IPTC data (APP13)");
            }

            // Remove other APP markers (APP3-APP12, APP14, APP15) but keep APP0 (JFIF)
            let before = segments.len();
            segments.retain(|s| {
                let m = s.marker();
                // Keep non-APP markers, APP0, and already-handled markers
                !(m > MARKER_APP2 && m < MARKER_APP13) && m != 0xEE && m != 0xEF
            });
            if segments.len() < before {
                report.add_modification("Stripped other APPn segments");
            }
        }

        if config.modify_comment_fields {
            let segments = jpeg.segments_mut();

            // Remove existing comments
            segments.retain(|s| s.marker() != MARKER_COM);

            // Add a new random comment
            let random_id = uuid::Uuid::new_v4().to_string();
            let comment_data = format!("{}", random_id);
            let comment_segment =
                JpegSegment::new_with_contents(MARKER_COM, Bytes::from(comment_data.into_bytes()));

            // Insert comment after the first segment (usually SOI marker area)
            if segments.len() > 1 {
                segments.insert(1, comment_segment);
            } else {
                segments.push(comment_segment);
            }
            report.add_modification("Added random comment segment");
        }

        // Encode JPEG
        let mut output = Vec::new();
        jpeg.encoder()
            .write_to(&mut output)
            .map_err(|e| AnonymizeError::FormatParsing {
                format: "JPEG".into(),
                detail: e.to_string(),
            })?;

        report.bytes_changed = (original_len as i64 - output.len() as i64).unsigned_abs() as usize;

        // Atomic write: write to temp file, then rename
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
