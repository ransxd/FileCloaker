pub mod jpeg;
pub mod png;
pub mod webp;
pub mod bmp;
pub mod gif;
pub mod tiff;
pub mod heic;
pub mod mp4;
pub mod mkv;
pub mod avi;
pub mod flv;
pub mod wmv;
pub mod ts;

use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::config::AnonymizeConfig;
use crate::error::AnonymizeError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FileFormat {
    Jpeg,
    Png,
    WebP,
    Bmp,
    Gif,
    Tiff,
    Heic,
    Mp4,
    Mkv,
    Avi,
    Flv,
    Wmv,
    Ts,
}

impl FileFormat {
    pub fn display_name(&self) -> &'static str {
        match self {
            FileFormat::Jpeg => "JPEG",
            FileFormat::Png => "PNG",
            FileFormat::WebP => "WebP",
            FileFormat::Bmp => "BMP",
            FileFormat::Gif => "GIF",
            FileFormat::Tiff => "TIFF",
            FileFormat::Heic => "HEIC",
            FileFormat::Mp4 => "MP4",
            FileFormat::Mkv => "MKV",
            FileFormat::Avi => "AVI",
            FileFormat::Flv => "FLV",
            FileFormat::Wmv => "WMV",
            FileFormat::Ts => "TS",
        }
    }

    #[allow(dead_code)]
    pub fn is_image(&self) -> bool {
        matches!(
            self,
            FileFormat::Jpeg
                | FileFormat::Png
                | FileFormat::WebP
                | FileFormat::Bmp
                | FileFormat::Gif
                | FileFormat::Tiff
                | FileFormat::Heic
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnonymizeReport {
    pub modifications: Vec<String>,
    pub bytes_changed: usize,
    pub metadata_stripped: bool,
    pub trailing_bytes_added: usize,
}

impl AnonymizeReport {
    pub fn new() -> Self {
        Self {
            modifications: Vec::new(),
            bytes_changed: 0,
            metadata_stripped: false,
            trailing_bytes_added: 0,
        }
    }

    pub fn add_modification(&mut self, msg: impl Into<String>) {
        self.modifications.push(msg.into());
    }
}

pub trait FileAnonymizer {
    fn anonymize(path: &Path, config: &AnonymizeConfig) -> Result<AnonymizeReport, AnonymizeError>;
    #[allow(dead_code)]
    fn supports_trailing_bytes() -> bool {
        true
    }
}

pub fn detect_format(data: &[u8]) -> Option<FileFormat> {
    if data.len() < 12 {
        return None;
    }

    // JPEG: FF D8 FF
    if data[0] == 0xFF && data[1] == 0xD8 && data[2] == 0xFF {
        return Some(FileFormat::Jpeg);
    }

    // PNG: 89 50 4E 47 0D 0A 1A 0A
    if data.len() >= 8 && data[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        return Some(FileFormat::Png);
    }

    // GIF: GIF87a or GIF89a
    if data.len() >= 6 && &data[..3] == b"GIF" {
        return Some(FileFormat::Gif);
    }

    // BMP: BM
    if data[0] == 0x42 && data[1] == 0x4D {
        return Some(FileFormat::Bmp);
    }

    // TIFF: II*\0 (little-endian) or MM\0* (big-endian)
    if (data[..4] == [0x49, 0x49, 0x2A, 0x00]) || (data[..4] == [0x4D, 0x4D, 0x00, 0x2A]) {
        return Some(FileFormat::Tiff);
    }

    // RIFF-based: WebP or AVI
    if data.len() >= 12 && &data[..4] == b"RIFF" {
        if &data[8..12] == b"WEBP" {
            return Some(FileFormat::WebP);
        }
        if &data[8..12] == b"AVI " {
            return Some(FileFormat::Avi);
        }
    }

    // FLV: FLV
    if data.len() >= 3 && &data[..3] == b"FLV" {
        return Some(FileFormat::Flv);
    }

    // WMV/ASF: 30 26 B2 75 8E 66 CF 11
    if data.len() >= 16
        && data[..4] == [0x30, 0x26, 0xB2, 0x75]
        && data[4..8] == [0x8E, 0x66, 0xCF, 0x11]
    {
        return Some(FileFormat::Wmv);
    }

    // MKV/WebM: EBML header 1A 45 DF A3
    if data.len() >= 4 && data[..4] == [0x1A, 0x45, 0xDF, 0xA3] {
        return Some(FileFormat::Mkv);
    }

    // ISOBMFF (MP4/MOV/HEIC): check for ftyp box
    if data.len() >= 12 && &data[4..8] == b"ftyp" {
        let brand = &data[8..12];
        // HEIC brands
        if brand == b"heic" || brand == b"heix" || brand == b"mif1" || brand == b"msf1" {
            return Some(FileFormat::Heic);
        }
        // MP4/MOV brands
        return Some(FileFormat::Mp4);
    }

    // MPEG-TS: sync byte 0x47 at 188-byte intervals
    if data.len() >= 564 && data[0] == 0x47 && data[188] == 0x47 && data[376] == 0x47 {
        return Some(FileFormat::Ts);
    }

    None
}

pub fn anonymize_file(
    path: &Path,
    format: &FileFormat,
    config: &AnonymizeConfig,
) -> Result<AnonymizeReport, AnonymizeError> {
    match format {
        FileFormat::Jpeg => jpeg::JpegAnonymizer::anonymize(path, config),
        FileFormat::Png => png::PngAnonymizer::anonymize(path, config),
        FileFormat::WebP => webp::WebPAnonymizer::anonymize(path, config),
        FileFormat::Bmp => bmp::BmpAnonymizer::anonymize(path, config),
        FileFormat::Gif => gif::GifAnonymizer::anonymize(path, config),
        FileFormat::Tiff => tiff::TiffAnonymizer::anonymize(path, config),
        FileFormat::Heic => heic::HeicAnonymizer::anonymize(path, config),
        FileFormat::Mp4 => mp4::Mp4Anonymizer::anonymize(path, config),
        FileFormat::Mkv => mkv::MkvAnonymizer::anonymize(path, config),
        FileFormat::Avi => avi::AviAnonymizer::anonymize(path, config),
        FileFormat::Flv => flv::FlvAnonymizer::anonymize(path, config),
        FileFormat::Wmv => wmv::WmvAnonymizer::anonymize(path, config),
        FileFormat::Ts => ts::TsAnonymizer::anonymize(path, config),
    }
}
