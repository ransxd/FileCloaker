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

<p align="center">
  <a href="#what-is-filecloaker">English</a> | <a href="#filecloaker-是什么">中文</a>
</p>

---

## What is FileCloaker?

Cloud storage services (Baidu Netdisk, Alibaba Cloud Drive, Google Drive, etc.) use **file deduplication** to link identical files across users by comparing file hashes (MD5, SHA-1, SHA-256, CRC32). If your file matches another user's upload, the service silently links them together.

**FileCloaker** modifies file hashes and metadata **without touching a single pixel or video frame**, making your files unique and untraceable.

## FileCloaker 是什么？

网盘服务（百度网盘、阿里云盘、Google Drive 等）通过**秒传/文件去重**技术，比对文件哈希（MD5、SHA-1、SHA-256、CRC32）来判断文件是否已存在。如果你的文件哈希与其他用户的上传匹配，网盘会将它们静默关联在一起。

**FileCloaker** 能修改文件的哈希和元数据，同时**不触碰任何一个像素或视频帧**，让你的文件独一无二、无法被追踪关联。

---

## Features | 功能特性

- **Pixel/Frame-level Lossless | 像素/帧级无损** — Only modifies container metadata, padding bytes, and trailing data. Actual pixels and frames are never decoded or re-encoded. | 仅修改容器元数据、填充字节和尾部数据，绝不解码或重编码实际内容。
- **13 Format Support | 13 种格式支持** — JPEG, PNG, WebP, BMP, GIF, TIFF, HEIC, MP4/MOV, MKV/WebM, AVI, FLV, WMV, MPEG-TS
- **Hash Verification | 哈希验证** — Computes MD5, SHA-1, SHA-256, CRC32 before and after processing. | 处理前后计算并对比四种哈希值。
- **Batch Processing | 批量处理** — Drag & drop files or folders, processed in parallel. | 拖拽文件或文件夹，并行处理。
- **Atomic File Safety | 原子写入安全** — Writes to temp file first, then renames. Crash-safe. | 先写临时文件再重命名，崩溃不损坏原文件。
- **Timestamp Randomization | 时间戳随机化** — Randomizes creation, modification, and access time. | 随机化创建、修改、访问时间（含 Windows 创建时间）。
- **Modern GUI | 现代界面** — Built with Tauri v2, lightweight (~10MB). | 基于 Tauri v2，轻量原生应用。

---

## How It Works | 工作原理

FileCloaker applies multiple techniques to change every file hash without altering visual/audio content:

FileCloaker 通过多种技术手段改变文件哈希，同时不影响视觉/音频内容：

| Technique | 技术手段 | Description | 描述 |
|-----------|---------|-------------|------|
| Metadata Stripping | 元数据清除 | Removes EXIF, XMP, IPTC, ICC profiles | 移除 EXIF、XMP、IPTC、ICC 配置文件 |
| Trailing Bytes | 尾部字节追加 | Appends random bytes after logical EOF | 在格式逻辑结尾后追加随机字节 |
| Container Padding | 容器填充修改 | Randomizes `free`/`Void`/`JUNK` padding | 随机化 free/Void/JUNK 等填充区域 |
| Comment Injection | 注释注入 | Adds random comment segments | 添加随机注释段 |
| Timestamp Randomization | 时间戳随机化 | Randomizes internal & filesystem timestamps | 随机化容器内部和文件系统时间戳 |

---

## Supported Formats | 支持格式

### Images | 图片
| Format | Method | 处理方式 |
|--------|--------|---------|
| JPEG | Strip APP1/APP2/APP13, modify COM | 清除 APP1/APP2/APP13 段，修改 COM 段 |
| PNG | Strip tEXt/zTXt/iTXt/eXIf/iCCP | 清除文本/EXIF/ICC 块 |
| WebP | Strip EXIF/XMP/ICCP RIFF chunks | 清除 RIFF 容器中的元数据块 |
| BMP | Randomize reserved header bytes | 随机化保留头字节，注入间隙数据 |
| GIF | Strip comment/XMP extensions | 清除注释/XMP 扩展块 |
| TIFF | Zero metadata IFD entries | 清零元数据 IFD 条目 |
| HEIC | Modify ISOBMFF boxes, add free boxes | 修改 ISOBMFF 元数据盒，添加 free 盒 |

### Videos | 视频
| Format | Method | 处理方式 |
|--------|--------|---------|
| MP4/MOV | Modify udta/meta, randomize timestamps | 修改 udta/meta，随机化 mvhd/tkhd 时间戳 |
| MKV/WebM | Randomize SegmentUID/DateUTC | 随机化 SegmentUID/DateUTC，添加 Void 元素 |
| AVI | Randomize INFO list, modify JUNK | 随机化 INFO 列表，修改 JUNK 填充 |
| FLV | Randomize onMetaData tag | 随机化 onMetaData 脚本标签 |
| WMV/ASF | Zero Content Description objects | 清零内容描述对象 |
| MPEG-TS | Randomize null packets & stuffing | 随机化空包载荷和填充字节 |

---

## Installation | 安装

Download from [Releases](https://github.com/ransxd/FileCloaker/releases):

从 [Releases](https://github.com/ransxd/FileCloaker/releases) 页面下载：

| File | Description | 说明 |
|------|-------------|------|
| `FileCloaker_v1.0.0_x64-setup.exe` | NSIS installer (recommended) | NSIS 安装包（推荐） |
| `FileCloaker_v1.0.0_x64.msi` | MSI installer | MSI 安装包 |
| `FileCloaker_v1.0.0_x64_portable.exe` | Portable, no install needed | 免安装便携版 |

---

## Usage | 使用方法

1. Launch FileCloaker | 启动 FileCloaker
2. Drag & drop files/folders, or click file/folder picker | 拖拽文件或文件夹，或点击「选择文件」/「选择文件夹」
3. Adjust settings if needed | 按需调整设置
4. Click **Start Processing** | 点击 **「开始处理」**
5. Expand file rows to see before/after hash comparison | 展开文件行查看处理前后哈希对比

---

## Build from Source | 从源码构建

### Prerequisites | 前置条件

- [Rust](https://rustup.rs/) (stable)
- [Node.js](https://nodejs.org/) >= 18
- Windows 10/11 + WebView2 runtime

### Steps | 步骤

```bash
git clone https://github.com/ransxd/FileCloaker.git
cd FileCloaker
npm install
npx tauri build
```

Output | 产物: `target/release/file-anonymizer.exe`

---

## Tech Stack | 技术栈

| Component | Technology |
|-----------|-----------|
| Backend | Rust |
| GUI Framework | Tauri v2 |
| Frontend | Vue 3 + TypeScript |
| Image Parsing | img-parts (segment-level, no pixel decoding) |
| Hashing | md-5, sha1, sha2, crc32fast |
| Parallelism | Rayon |

---

## Known Limitations | 已知限制

- **Perceptual Hashing | 感知哈希**: If a cloud service uses perceptual hashing (content fingerprinting) instead of file-level hashing, FileCloaker cannot bypass it without re-encoding. However, the vast majority of services only use file-level hashes. | 如果网盘使用感知哈希（内容指纹）而非文件级哈希，本工具无法绕过。但绝大多数网盘仅使用文件级哈希做秒传判断。
- **HEIC**: Complex multi-image HEIC files may have partial metadata coverage. | 复杂的多图像 HEIC 文件可能存在部分元数据覆盖不完整的情况。

## License

[MIT](LICENSE)
