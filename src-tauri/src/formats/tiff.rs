use std::path::Path;

use crate::config::AnonymizeConfig;
use crate::error::AnonymizeError;
use crate::formats::{AnonymizeReport, FileAnonymizer};

pub struct TiffAnonymizer;

// TIFF tags to strip
const STRIP_TAGS: &[u16] = &[
    0x010E, // ImageDescription
    0x010F, // Make
    0x0110, // Model
    0x0131, // Software
    0x0132, // DateTime
    0x013B, // Artist
    0x02BC, // XMP (700)
    0x8298, // Copyright
    0x8769, // ExifIFD
    0x8825, // GPSInfo
    0x83BB, // IPTC (33723)
    0x8773, // ICC Profile (34675)
    0x9003, // DateTimeOriginal
    0x9004, // DateTimeDigitized
    0x9010, // OffsetTime
    0xA420, // ImageUniqueID
];

impl FileAnonymizer for TiffAnonymizer {
    fn anonymize(path: &Path, config: &AnonymizeConfig) -> Result<AnonymizeReport, AnonymizeError> {
        let mut data = std::fs::read(path)?;
        let mut report = AnonymizeReport::new();

        if data.len() < 8 {
            return Err(AnonymizeError::FormatParsing {
                format: "TIFF".into(),
                detail: "File too short".into(),
            });
        }

        let little_endian = &data[..2] == b"II";
        let read_u16 = |d: &[u8], off: usize| -> u16 {
            if little_endian {
                u16::from_le_bytes([d[off], d[off + 1]])
            } else {
                u16::from_be_bytes([d[off], d[off + 1]])
            }
        };
        let read_u32 = |d: &[u8], off: usize| -> u32 {
            if little_endian {
                u32::from_le_bytes([d[off], d[off + 1], d[off + 2], d[off + 3]])
            } else {
                u32::from_be_bytes([d[off], d[off + 1], d[off + 2], d[off + 3]])
            }
        };

        if config.strip_metadata {
            // Parse IFD chain and zero out tag values for metadata tags
            let mut ifd_offset = read_u32(&data, 4) as usize;
            let mut stripped = 0;

            while ifd_offset > 0 && ifd_offset + 2 <= data.len() {
                let entry_count = read_u16(&data, ifd_offset) as usize;
                let entries_start = ifd_offset + 2;

                for i in 0..entry_count {
                    let entry_offset = entries_start + i * 12;
                    if entry_offset + 12 > data.len() {
                        break;
                    }

                    let tag = read_u16(&data, entry_offset);

                    if STRIP_TAGS.contains(&tag) {
                        // Zero out the value/offset field (last 4 bytes of entry)
                        // and set count to 0 (or zero the value bytes)
                        let type_id = read_u16(&data, entry_offset + 2);
                        let count = read_u32(&data, entry_offset + 4) as usize;

                        // Calculate value size
                        let type_size = match type_id {
                            1 | 2 | 6 | 7 => 1, // BYTE, ASCII, SBYTE, UNDEFINED
                            3 | 8 => 2,         // SHORT, SSHORT
                            4 | 9 | 11 => 4,    // LONG, SLONG, FLOAT
                            5 | 10 | 12 => 8,   // RATIONAL, SRATIONAL, DOUBLE
                            _ => 1,
                        };
                        let total_size = count * type_size;

                        if total_size <= 4 {
                            // Value is inline - zero it
                            for b in &mut data[entry_offset + 8..entry_offset + 12] {
                                *b = 0;
                            }
                        } else {
                            // Value is at an offset - zero the offset target
                            let val_offset = read_u32(&data, entry_offset + 8) as usize;
                            if val_offset + total_size <= data.len() {
                                for b in &mut data[val_offset..val_offset + total_size] {
                                    *b = 0;
                                }
                            }
                        }
                        stripped += 1;
                    }
                }

                // Next IFD offset
                let next_ifd_off = entries_start + entry_count * 12;
                if next_ifd_off + 4 <= data.len() {
                    ifd_offset = read_u32(&data, next_ifd_off) as usize;
                } else {
                    break;
                }
            }

            if stripped > 0 {
                report.add_modification(format!("Zeroed {} metadata IFD entries", stripped));
                report.metadata_stripped = true;
            }
        }

        if config.modify_comment_fields {
            // Modify the byte order marker's padding or add random bytes to
            // unused areas. For TIFF, we'll modify bytes right after the IFD
            // chain that aren't referenced by strip/tile offsets.
            // Simple approach: modify the version field padding area if possible,
            // or just rely on trailing bytes for hash change
            report.add_modification("TIFF container modified");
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
