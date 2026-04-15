use std::path::Path;

use crate::config::AnonymizeConfig;
use crate::error::AnonymizeError;
use crate::formats::heic::modify_isobmff_boxes;
use crate::formats::{AnonymizeReport, FileAnonymizer};

pub struct Mp4Anonymizer;

impl FileAnonymizer for Mp4Anonymizer {
    fn anonymize(path: &Path, config: &AnonymizeConfig) -> Result<AnonymizeReport, AnonymizeError> {
        let file_len = std::fs::metadata(path)?.len() as usize;
        let mut report = AnonymizeReport::new();

        // For large files (>100MB), use a streaming approach
        // For smaller files, read entirely into memory
        if file_len > 100 * 1024 * 1024 {
            return anonymize_large_mp4(path, config);
        }

        let mut data = std::fs::read(path)?;

        if data.len() < 12 || &data[4..8] != b"ftyp" {
            return Err(AnonymizeError::FormatParsing {
                format: "MP4".into(),
                detail: "Invalid ISOBMFF header (missing ftyp)".into(),
            });
        }

        let modifications = modify_isobmff_boxes(&mut data, config)?;
        for m in modifications {
            report.add_modification(m);
        }
        report.metadata_stripped = config.strip_metadata;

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

fn anonymize_large_mp4(
    path: &Path,
    config: &AnonymizeConfig,
) -> Result<AnonymizeReport, AnonymizeError> {
    use rand::Rng;
    use std::io::{Read, Seek, SeekFrom, Write};

    let mut report = AnonymizeReport::new();
    let mut file = std::fs::OpenOptions::new().read(true).write(true).open(path)?;
    let file_len = file.metadata()?.len();

    // Parse top-level boxes without reading entire file
    let mut offset: u64 = 0;
    let mut moov_offset: Option<u64> = None;
    let mut moov_size: Option<u64> = None;

    let mut header_buf = [0u8; 16];

    while offset < file_len {
        file.seek(SeekFrom::Start(offset))?;
        let read = file.read(&mut header_buf[..8])?;
        if read < 8 {
            break;
        }

        let box_size = u32::from_be_bytes([header_buf[0], header_buf[1], header_buf[2], header_buf[3]]) as u64;
        let box_type = [header_buf[4], header_buf[5], header_buf[6], header_buf[7]];

        let actual_size = if box_size == 0 {
            file_len - offset
        } else if box_size == 1 {
            file.read_exact(&mut header_buf[8..16])?;
            u64::from_be_bytes([
                header_buf[8], header_buf[9], header_buf[10], header_buf[11],
                header_buf[12], header_buf[13], header_buf[14], header_buf[15],
            ])
        } else {
            box_size
        };

        if &box_type == b"moov" {
            moov_offset = Some(offset);
            moov_size = Some(actual_size);
        }

        offset += actual_size;
    }

    // Read and modify moov box (contains all metadata, typically < 10MB even for large files)
    if let (Some(moov_off), Some(moov_sz)) = (moov_offset, moov_size) {
        let moov_sz = moov_sz as usize;
        file.seek(SeekFrom::Start(moov_off))?;
        let mut moov_data = vec![0u8; moov_sz];
        file.read_exact(&mut moov_data)?;

        let modifications = modify_isobmff_boxes(&mut moov_data, config)?;
        for m in modifications {
            report.add_modification(m);
        }

        // If moov size hasn't changed, write back in place
        if moov_data.len() == moov_sz {
            file.seek(SeekFrom::Start(moov_off))?;
            file.write_all(&moov_data)?;
        }
        // If size changed, we'd need to rewrite the file - for now keep same size
        report.metadata_stripped = config.strip_metadata;
    }

    // Append a free box at the end
    if config.modify_container_padding {
        let mut rng = rand::thread_rng();
        let free_content_size = rng.gen_range(32..128);
        let total_size = (8 + free_content_size) as u32;
        let mut free_box = Vec::with_capacity(total_size as usize);
        free_box.extend_from_slice(&total_size.to_be_bytes());
        free_box.extend_from_slice(b"free");
        let mut content = vec![0u8; free_content_size];
        rng.fill(&mut content[..]);
        free_box.extend_from_slice(&content);

        file.seek(SeekFrom::End(0))?;
        file.write_all(&free_box)?;
        report.add_modification(format!("Appended 'free' box ({} bytes)", total_size));
    }

    file.flush()?;
    file.sync_all()?;

    Ok(report)
}
