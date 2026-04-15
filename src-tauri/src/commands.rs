use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::command;
use walkdir::WalkDir;

use crate::config::AnonymizeConfig;
use crate::formats::{self, FileFormat};
use crate::hash::{self, FileHashes};
use crate::pipeline::{self, ProcessResult};

#[derive(Debug, Serialize)]
pub struct DetectResult {
    pub path: String,
    pub format: Option<FileFormat>,
    pub format_name: Option<String>,
    pub size: u64,
}

#[command]
pub fn get_default_config() -> AnonymizeConfig {
    AnonymizeConfig::default()
}

#[command]
pub fn detect_format(path: String) -> Result<DetectResult, String> {
    let p = Path::new(&path);
    if !p.exists() {
        return Err(format!("File not found: {}", path));
    }

    let metadata = std::fs::metadata(p).map_err(|e| e.to_string())?;
    let size = metadata.len();

    let header = std::fs::read(p).map_err(|e| e.to_string())?;
    let header_bytes = &header[..header.len().min(4096)];

    let format = formats::detect_format(header_bytes);

    Ok(DetectResult {
        path,
        format_name: format.as_ref().map(|f| f.display_name().to_string()),
        format,
        size,
    })
}

#[command]
pub fn compute_file_hashes(path: String) -> Result<FileHashes, String> {
    let p = Path::new(&path);
    hash::compute_hashes(p).map_err(|e| e.to_string())
}

#[command]
pub async fn process_files(
    paths: Vec<String>,
    config: AnonymizeConfig,
) -> Result<Vec<ProcessResult>, String> {
    // Expand directories into individual files
    let mut file_paths: Vec<PathBuf> = Vec::new();

    for path_str in &paths {
        let p = Path::new(path_str);
        if p.is_dir() {
            for entry in WalkDir::new(p).into_iter().filter_map(|e| e.ok()) {
                if entry.file_type().is_file() {
                    file_paths.push(entry.path().to_path_buf());
                }
            }
        } else if p.is_file() {
            file_paths.push(p.to_path_buf());
        }
    }

    // Process files using rayon for parallelism
    let path_refs: Vec<&Path> = file_paths.iter().map(|p| p.as_path()).collect();
    let results = pipeline::process_files(&path_refs, &config);

    Ok(results)
}

#[command]
pub fn scan_directory(path: String) -> Result<Vec<DetectResult>, String> {
    let p = Path::new(&path);
    if !p.is_dir() {
        return Err("Not a directory".into());
    }

    let mut results = Vec::new();

    for entry in WalkDir::new(p)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
    {
        let file_path = entry.path();
        let metadata = match std::fs::metadata(file_path) {
            Ok(m) => m,
            Err(_) => continue,
        };

        let header = match std::fs::read(file_path) {
            Ok(d) => d,
            Err(_) => continue,
        };
        let header_bytes = &header[..header.len().min(4096)];
        let format = formats::detect_format(header_bytes);

        if format.is_some() {
            results.push(DetectResult {
                path: file_path.to_string_lossy().to_string(),
                format_name: format.as_ref().map(|f| f.display_name().to_string()),
                format,
                size: metadata.len(),
            });
        }
    }

    Ok(results)
}
