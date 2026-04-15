import { reactive } from "vue";
import { invoke } from "@tauri-apps/api/core";

export interface FileEntry {
  path: string;
  name: string;
  format: string | null;
  formatName: string | null;
  size: number;
  status: "pending" | "processing" | "done" | "error";
  error: string | null;
  beforeHashes: FileHashes | null;
  afterHashes: FileHashes | null;
  modifications: string[];
}

export interface FileHashes {
  md5: string;
  sha1: string;
  sha256: string;
  crc32: string;
  file_size: number;
}

export interface AnonymizeConfig {
  strip_metadata: boolean;
  randomize_metadata: boolean;
  append_trailing_bytes: boolean;
  trailing_bytes_min: number;
  trailing_bytes_max: number;
  modify_container_padding: boolean;
  randomize_timestamps: boolean;
  modify_comment_fields: boolean;
  verify_hash_change: boolean;
}

export interface ProcessResult {
  path: string;
  format: string | null;
  success: boolean;
  error: string | null;
  report: {
    modifications: string[];
    bytes_changed: number;
    metadata_stripped: boolean;
    trailing_bytes_added: number;
  } | null;
  before_hashes: FileHashes | null;
  after_hashes: FileHashes | null;
}

export const store = reactive({
  files: [] as FileEntry[],
  config: {
    strip_metadata: true,
    randomize_metadata: false,
    append_trailing_bytes: true,
    trailing_bytes_min: 16,
    trailing_bytes_max: 64,
    modify_container_padding: true,
    randomize_timestamps: true,
    modify_comment_fields: true,
    verify_hash_change: true,
  } as AnonymizeConfig,
  processing: false,
  progress: { current: 0, total: 0 },
  logs: [] as string[],
  showSettings: false,
});

export function addLog(msg: string) {
  const time = new Date().toLocaleTimeString();
  store.logs.unshift(`[${time}] ${msg}`);
  if (store.logs.length > 500) {
    store.logs.length = 500;
  }
}

export async function addFiles(paths: string[]) {
  for (const path of paths) {
    // Check if already added
    if (store.files.some((f) => f.path === path)) continue;

    try {
      const result: any = await invoke("detect_format", { path });
      if (result.format) {
        store.files.push({
          path: result.path,
          name: result.path.split(/[/\\]/).pop() || result.path,
          format: result.format,
          formatName: result.format_name,
          size: result.size,
          status: "pending",
          error: null,
          beforeHashes: null,
          afterHashes: null,
          modifications: [],
        });
        addLog(`Added: ${result.path} (${result.format_name})`);
      } else {
        addLog(`Skipped unsupported file: ${path}`);
      }
    } catch (e: any) {
      addLog(`Error detecting format for ${path}: ${e}`);
    }
  }
}

export async function scanDirectory(dirPath: string) {
  try {
    const results: any[] = await invoke("scan_directory", { path: dirPath });
    for (const r of results) {
      if (!store.files.some((f) => f.path === r.path)) {
        store.files.push({
          path: r.path,
          name: r.path.split(/[/\\]/).pop() || r.path,
          format: r.format,
          formatName: r.format_name,
          size: r.size,
          status: "pending",
          error: null,
          beforeHashes: null,
          afterHashes: null,
          modifications: [],
        });
      }
    }
    addLog(`Scanned directory: ${dirPath}, found ${results.length} supported files`);
  } catch (e: any) {
    addLog(`Error scanning directory: ${e}`);
  }
}

export async function processAllFiles() {
  const pendingFiles = store.files.filter((f) => f.status === "pending");
  if (pendingFiles.length === 0) {
    addLog("No pending files to process");
    return;
  }

  store.processing = true;
  store.progress = { current: 0, total: pendingFiles.length };

  // Mark all as processing
  for (const f of pendingFiles) {
    f.status = "processing";
  }

  try {
    const paths = pendingFiles.map((f) => f.path);
    const results: ProcessResult[] = await invoke("process_files", {
      paths,
      config: store.config,
    });

    for (const result of results) {
      const file = store.files.find((f) => f.path === result.path);
      if (file) {
        if (result.success) {
          file.status = "done";
          file.beforeHashes = result.before_hashes;
          file.afterHashes = result.after_hashes;
          file.modifications = result.report?.modifications || [];
          addLog(`Done: ${file.name}`);
        } else {
          file.status = "error";
          file.error = result.error;
          addLog(`Error: ${file.name} - ${result.error}`);
        }
        store.progress.current++;
      }
    }
  } catch (e: any) {
    addLog(`Processing error: ${e}`);
    for (const f of pendingFiles) {
      if (f.status === "processing") {
        f.status = "error";
        f.error = String(e);
      }
    }
  }

  store.processing = false;
  const succeeded = pendingFiles.filter((f) => f.status === "done").length;
  const failed = pendingFiles.filter((f) => f.status === "error").length;
  addLog(`Batch complete: ${succeeded} succeeded, ${failed} failed`);
}

export function removeFile(index: number) {
  store.files.splice(index, 1);
}

export function clearFiles() {
  store.files = [];
}

export function resetFiles() {
  for (const f of store.files) {
    f.status = "pending";
    f.error = null;
    f.beforeHashes = null;
    f.afterHashes = null;
    f.modifications = [];
  }
}

export function formatBytes(bytes: number): string {
  if (bytes === 0) return "0 B";
  const k = 1024;
  const sizes = ["B", "KB", "MB", "GB"];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + " " + sizes[i];
}
