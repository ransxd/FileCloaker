<script setup lang="ts">
import { ref } from "vue";
import { addFiles, scanDirectory, addLog } from "../stores/fileStore";
import { open } from "@tauri-apps/plugin-dialog";

const isDragging = ref(false);

async function handleDrop(event: DragEvent) {
  isDragging.value = false;
  event.preventDefault();

  const files = event.dataTransfer?.files;
  if (!files) return;

  const paths: string[] = [];
  for (let i = 0; i < files.length; i++) {
    const file = files[i] as any;
    if (file.path) {
      paths.push(file.path);
    }
  }

  if (paths.length > 0) {
    await addFiles(paths);
  }
}

function handleDragOver(event: DragEvent) {
  event.preventDefault();
  isDragging.value = true;
}

function handleDragLeave() {
  isDragging.value = false;
}

async function openFilePicker() {
  try {
    const selected = await open({
      multiple: true,
      filters: [
        {
          name: "Media Files",
          extensions: [
            "jpg", "jpeg", "png", "bmp", "webp", "gif", "tiff", "tif", "heic", "heif",
            "mp4", "mov", "mkv", "avi", "flv", "wmv", "ts", "m2ts", "mts",
          ],
        },
        { name: "All Files", extensions: ["*"] },
      ],
    });

    if (selected) {
      const paths = Array.isArray(selected) ? selected : [selected];
      await addFiles(paths);
    }
  } catch (e: any) {
    addLog(`File picker error: ${e}`);
  }
}

async function openFolderPicker() {
  try {
    const selected = await open({
      directory: true,
      multiple: false,
    });

    if (selected && typeof selected === "string") {
      await scanDirectory(selected);
    }
  } catch (e: any) {
    addLog(`Folder picker error: ${e}`);
  }
}
</script>

<template>
  <div
    class="dropzone"
    :class="{ dragging: isDragging }"
    @drop="handleDrop"
    @dragover="handleDragOver"
    @dragleave="handleDragLeave"
  >
    <div class="dropzone-content">
      <div class="dropzone-icon">
        <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
          <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
          <polyline points="17 8 12 3 7 8" />
          <line x1="12" y1="3" x2="12" y2="15" />
        </svg>
      </div>
      <p class="dropzone-text">拖拽文件或文件夹到此处</p>
      <p class="dropzone-hint">支持 JPG/PNG/BMP/WebP/GIF/TIFF/HEIC/MP4/MKV/AVI/MOV/FLV/WMV/TS</p>
      <div class="dropzone-buttons">
        <button class="btn" @click="openFilePicker">选择文件</button>
        <button class="btn" @click="openFolderPicker">选择文件夹</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.dropzone {
  border: 2px dashed var(--border);
  border-radius: 12px;
  padding: 32px;
  text-align: center;
  transition: all 0.2s;
  cursor: pointer;
}

.dropzone.dragging {
  border-color: var(--accent);
  background: rgba(74, 158, 255, 0.05);
}

.dropzone:hover {
  border-color: var(--text-dim);
}

.dropzone-content {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
}

.dropzone-icon {
  color: var(--text-dim);
  margin-bottom: 4px;
}

.dropzone-text {
  font-size: 15px;
  color: var(--text);
}

.dropzone-hint {
  font-size: 12px;
  color: var(--text-dim);
}

.dropzone-buttons {
  display: flex;
  gap: 8px;
  margin-top: 8px;
}
</style>
