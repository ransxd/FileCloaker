# FileCloaker

> Lossless file anonymization tool that prevents cloud storage deduplication tracking.
>
> 无损文件反关联工具 —— 防止网盘通过秒传/哈希匹配关联你的文件。

<p align="center">
  <img src="https://img.shields.io/badge/Platform-Windows-blue" />
  <img src="https://img.shields.io/badge/Built%20with-Tauri%20v2-orange" />
  <img src="https://img.shields.io/badge/Language-Rust-red" />
  <img src="https://img.shields.io/badge/License-MIT-green" />
</p>

## What is FileCloaker?

Cloud storage services (Baidu Netdisk, Alibaba Cloud Drive, Google Drive, etc.) use **file deduplication** (秒传) to link identical files across users by comparing file hashes (MD5, SHA-1, SHA-256, CRC32). If your file matches another user's upload, the service silently links them together.

**FileCloaker** modifies file hashes and metadata **without touching a single pixel or video frame**, making your files unique and untraceable.

## Features

- **Pixel/Frame-level Lossless** — Only modifies container metadata, padding bytes, and appends trailing data. Actual image pixels and video frames are never decoded or re-encoded.
- **13 Format Support** — JPEG, PNG, WebP, BMP, GIF, TIFF, HEIC, MP4/MOV, MKV/WebM, AVI, FLV, WMV, MPEG-TS
- **Hash Verification** — Computes MD5, SHA-1, SHA-256, CRC32 before and after processing to confirm changes
- **Batch Processing** — Drag & drop files or entire folders, processed in parallel via Rayon
- **Atomic File Safety** — Writes to temp file first, then renames. A crash will never corrupt your originals
- **Timestamp Randomization** — Randomizes creation, modification, and access timestamps (including Windows creation time)
- **Modern GUI** — Built with Tauri v2, lightweight native app (~10MB)

## How It Works

FileCloaker applies multiple modifications to change every hash without altering visual/audio content:

| Technique | Description |
|-----------|-------------|
| **Metadata Stripping** | Removes EXIF, XMP, IPTC, ICC profiles, and other metadata |
| **Trailing Bytes** | Appends random bytes after the format's logical EOF marker |
| **Container Padding** | Randomizes `free` atoms (MP4), `Void` elements (MKV), `JUNK` chunks (AVI), etc. |
| **Comment Injection** | Adds random comment segments (JPEG COM, PNG tEXt, GIF Comment Extension) |
| **Timestamp Randomization** | Randomizes internal container timestamps and filesystem timestamps |

## Supported Formats

### Images
| Format | Method |
|--------|--------|
| JPEG | Strip APP1/APP2/APP13 segments, modify COM segments |
| PNG | Strip tEXt/zTXt/iTXt/eXIf/iCCP chunks |
| WebP | Strip EXIF/XMP/ICCP RIFF chunks |
| BMP | Randomize reserved header bytes, inject gap data |
| GIF | Strip comment/XMP extensions, add random comments |
| TIFF | Zero metadata IFD entries |
| HEIC | Modify ISOBMFF metadata boxes, add free boxes |

### Videos
| Format | Method |
|--------|--------|
| MP4/MOV | Modify udta/meta boxes, randomize mvhd/tkhd timestamps, add free atoms |
| MKV/WebM | Randomize SegmentUID/DateUTC, strip Tags, add Void elements |
| AVI | Randomize INFO list chunks, modify JUNK padding |
| FLV | Randomize onMetaData script tag, modify header reserved bits |
| WMV/ASF | Zero Content Description objects, randomize File Properties |
| MPEG-TS | Randomize null packet payloads and adaptation field stuffing |

## Installation

Download the latest release from [Releases](https://github.com/ransxd/FileCloaker/releases):

- **`FileCloaker_x64-setup.exe`** — NSIS installer (recommended)
- **`FileCloaker_x64.msi`** — MSI installer
- **`FileCloaker.exe`** — Portable executable (no installation needed)

## Usage

1. Launch FileCloaker
2. Drag & drop files or folders into the window (or click "选择文件" / "选择文件夹")
3. Adjust settings if needed (click "设置")
4. Click **"开始处理"**
5. Expand any file row to see before/after hash comparison

## Build from Source

### Prerequisites

- [Rust](https://rustup.rs/) (stable)
- [Node.js](https://nodejs.org/) >= 18
- Windows 10/11 with WebView2 runtime

### Steps

```bash
git clone https://github.com/ransxd/FileCloaker.git
cd FileCloaker
npm install
npx tauri build
```

Output: `target/release/file-anonymizer.exe`

## Tech Stack

| Component | Technology |
|-----------|-----------|
| Backend | Rust |
| GUI Framework | Tauri v2 |
| Frontend | Vue 3 + TypeScript |
| Image Parsing | img-parts (segment-level, no pixel decoding) |
| Hashing | md-5, sha1, sha2, crc32fast |
| Parallelism | Rayon |

## Known Limitations

- **Perceptual Hashing**: If a cloud service uses perceptual hashing (content fingerprinting) rather than file-level hashing, FileCloaker cannot bypass it without re-encoding. However, the vast majority of cloud services only use file-level hashes for deduplication.
- **HEIC**: Complex multi-image HEIC files may have partial metadata coverage.

## License

MIT
