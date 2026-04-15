<script setup lang="ts">
import { ref } from "vue";
import { store, removeFile, formatBytes, type FileEntry } from "../stores/fileStore";

const expandedIndex = ref<number | null>(null);

function toggleExpand(index: number) {
  expandedIndex.value = expandedIndex.value === index ? null : index;
}

function statusIcon(status: FileEntry["status"]): string {
  switch (status) {
    case "pending": return "\u25CB"; // circle
    case "processing": return "\u25CE"; // bullseye
    case "done": return "\u2713"; // checkmark
    case "error": return "\u2717"; // x
  }
}

function statusClass(status: FileEntry["status"]): string {
  return `status-${status}`;
}

function formatIcon(formatName: string | null): string {
  if (!formatName) return "";
  const images = ["JPEG", "PNG", "BMP", "WebP", "GIF", "TIFF", "HEIC"];
  return images.includes(formatName) ? "img" : "vid";
}
</script>

<template>
  <div class="file-list" v-if="store.files.length > 0">
    <div class="file-list-header">
      <span class="col-status"></span>
      <span class="col-type">类型</span>
      <span class="col-name">文件名</span>
      <span class="col-size">大小</span>
      <span class="col-format">格式</span>
      <span class="col-actions"></span>
    </div>

    <div
      v-for="(file, index) in store.files"
      :key="file.path"
      class="file-item-wrapper"
    >
      <div class="file-item" @click="toggleExpand(index)">
        <span class="col-status" :class="statusClass(file.status)">
          {{ statusIcon(file.status) }}
        </span>
        <span class="col-type">
          <span class="type-badge" :class="formatIcon(file.formatName)">
            {{ formatIcon(file.formatName) === 'img' ? 'IMG' : 'VID' }}
          </span>
        </span>
        <span class="col-name" :title="file.path">{{ file.name }}</span>
        <span class="col-size">{{ formatBytes(file.size) }}</span>
        <span class="col-format">{{ file.formatName || 'Unknown' }}</span>
        <span class="col-actions">
          <button
            class="btn-remove"
            @click.stop="removeFile(index)"
            :disabled="store.processing"
            title="移除"
          >
            &times;
          </button>
        </span>
      </div>

      <!-- Expanded detail -->
      <div class="file-detail" v-if="expandedIndex === index">
        <div class="detail-section" v-if="file.error">
          <div class="detail-label error-text">Error:</div>
          <div class="detail-value error-text">{{ file.error }}</div>
        </div>

        <div class="detail-section" v-if="file.modifications.length > 0">
          <div class="detail-label">Modifications:</div>
          <ul class="mod-list">
            <li v-for="mod in file.modifications" :key="mod">{{ mod }}</li>
          </ul>
        </div>

        <div class="hash-compare" v-if="file.beforeHashes && file.afterHashes">
          <table class="hash-table">
            <thead>
              <tr>
                <th>Algorithm</th>
                <th>Before</th>
                <th>After</th>
                <th>Changed</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="algo in ['md5', 'sha1', 'sha256', 'crc32']" :key="algo">
                <td class="algo-name">{{ algo.toUpperCase() }}</td>
                <td class="hash-val">{{ (file.beforeHashes as any)[algo] }}</td>
                <td class="hash-val">{{ (file.afterHashes as any)[algo] }}</td>
                <td>
                  <span
                    class="change-badge"
                    :class="{
                      changed: (file.beforeHashes as any)[algo] !== (file.afterHashes as any)[algo],
                      unchanged: (file.beforeHashes as any)[algo] === (file.afterHashes as any)[algo],
                    }"
                  >
                    {{ (file.beforeHashes as any)[algo] !== (file.afterHashes as any)[algo] ? 'Changed' : 'SAME!' }}
                  </span>
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <div class="detail-path">
          <span class="detail-label">Path:</span>
          <span class="path-text">{{ file.path }}</span>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.file-list {
  flex: 1;
  overflow-y: auto;
  border: 1px solid var(--border);
  border-radius: 8px;
}

.file-list-header {
  display: grid;
  grid-template-columns: 32px 48px 1fr 80px 72px 36px;
  gap: 8px;
  padding: 8px 12px;
  font-size: 12px;
  color: var(--text-dim);
  border-bottom: 1px solid var(--border);
  position: sticky;
  top: 0;
  background: var(--bg-card);
  z-index: 1;
}

.file-item {
  display: grid;
  grid-template-columns: 32px 48px 1fr 80px 72px 36px;
  gap: 8px;
  padding: 8px 12px;
  font-size: 13px;
  cursor: pointer;
  transition: background 0.1s;
  border-bottom: 1px solid var(--border);
}

.file-item:hover {
  background: var(--bg-hover);
}

.col-status {
  text-align: center;
  font-size: 14px;
}

.status-pending { color: var(--text-dim); }
.status-processing { color: var(--warning); animation: pulse 1s infinite; }
.status-done { color: var(--success); }
.status-error { color: var(--error); }

@keyframes pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.4; }
}

.col-name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.col-size, .col-format {
  color: var(--text-dim);
  font-size: 12px;
}

.type-badge {
  display: inline-block;
  padding: 1px 6px;
  border-radius: 3px;
  font-size: 10px;
  font-weight: 600;
}

.type-badge.img {
  background: #2d4a2d;
  color: #8bc34a;
}

.type-badge.vid {
  background: #2d3a4a;
  color: #64b5f6;
}

.btn-remove {
  background: none;
  border: none;
  color: var(--text-dim);
  font-size: 18px;
  cursor: pointer;
  padding: 0 4px;
  line-height: 1;
}

.btn-remove:hover:not(:disabled) {
  color: var(--error);
}

.file-detail {
  padding: 12px 20px;
  background: var(--bg-card);
  border-bottom: 1px solid var(--border);
  font-size: 12px;
}

.detail-section {
  margin-bottom: 8px;
}

.detail-label {
  color: var(--text-dim);
  font-size: 11px;
  text-transform: uppercase;
  margin-bottom: 4px;
}

.error-text {
  color: var(--error);
}

.mod-list {
  list-style: none;
  padding: 0;
}

.mod-list li {
  padding: 2px 0;
  color: var(--text);
}

.mod-list li::before {
  content: "\2022 ";
  color: var(--accent);
}

.hash-table {
  width: 100%;
  border-collapse: collapse;
  margin: 8px 0;
  font-size: 11px;
}

.hash-table th {
  text-align: left;
  padding: 4px 8px;
  color: var(--text-dim);
  border-bottom: 1px solid var(--border);
}

.hash-table td {
  padding: 4px 8px;
  border-bottom: 1px solid var(--border);
}

.algo-name {
  font-weight: 600;
  width: 70px;
}

.hash-val {
  font-family: 'Consolas', 'Monaco', monospace;
  max-width: 200px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.change-badge {
  padding: 1px 6px;
  border-radius: 3px;
  font-size: 10px;
  font-weight: 600;
}

.change-badge.changed {
  background: #1b3a1b;
  color: var(--success);
}

.change-badge.unchanged {
  background: #3a1b1b;
  color: var(--error);
}

.detail-path {
  margin-top: 8px;
}

.path-text {
  font-family: 'Consolas', 'Monaco', monospace;
  font-size: 11px;
  color: var(--text-dim);
  margin-left: 8px;
}
</style>
