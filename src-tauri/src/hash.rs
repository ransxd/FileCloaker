use crc32fast::Hasher as Crc32Hasher;
use md5::{Digest as _, Md5};
use serde::{Deserialize, Serialize};
use sha1::Sha1;
use sha2::Sha256;
use std::io::Read;
use std::path::Path;

use crate::error::AnonymizeError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FileHashes {
    pub md5: String,
    pub sha1: String,
    pub sha256: String,
    pub crc32: String,
    pub file_size: u64,
}

pub fn compute_hashes(path: &Path) -> Result<FileHashes, AnonymizeError> {
    let mut file = std::fs::File::open(path)?;
    let file_size = file.metadata()?.len();

    let mut md5_hasher = Md5::new();
    let mut sha1_hasher = Sha1::new();
    let mut sha256_hasher = Sha256::new();
    let mut crc32_hasher = Crc32Hasher::new();

    let mut buffer = [0u8; 65536];
    loop {
        let bytes_read = file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        let chunk = &buffer[..bytes_read];
        md5_hasher.update(chunk);
        sha1_hasher.update(chunk);
        sha256_hasher.update(chunk);
        crc32_hasher.update(chunk);
    }

    Ok(FileHashes {
        md5: format!("{:x}", md5_hasher.finalize()),
        sha1: format!("{:x}", sha1_hasher.finalize()),
        sha256: format!("{:x}", sha256_hasher.finalize()),
        crc32: format!("{:08x}", crc32_hasher.finalize()),
        file_size,
    })
}
