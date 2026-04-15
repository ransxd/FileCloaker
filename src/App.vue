<script setup lang="ts">
import DropZone from "./components/DropZone.vue";
import FileList from "./components/FileList.vue";
import ProgressBar from "./components/ProgressBar.vue";
import SettingsPanel from "./components/SettingsPanel.vue";
import LogPanel from "./components/LogPanel.vue";
import {
  store,
  processAllFiles,
  clearFiles,
  resetFiles,
} from "./stores/fileStore";
</script>

<template>
  <div class="app">
    <header class="header">
      <h1>文件反关联工具</h1>
      <p class="subtitle">修改文件哈希与元数据，防止网盘秒传关联</p>
      <div class="header-actions">
        <button
          class="btn btn-settings"
          @click="store.showSettings = !store.showSettings"
        >
          {{ store.showSettings ? "隐藏设置" : "设置" }}
        </button>
      </div>
    </header>

    <SettingsPanel v-if="store.showSettings" />

    <main class="main">
      <DropZone />

      <div class="toolbar" v-if="store.files.length > 0">
        <span class="file-count">{{ store.files.length }} 个文件</span>
        <div class="toolbar-actions">
          <button class="btn btn-secondary" @click="resetFiles" :disabled="store.processing">
            重置状态
          </button>
          <button class="btn btn-secondary" @click="clearFiles" :disabled="store.processing">
            清空列表
          </button>
          <button
            class="btn btn-primary"
            @click="processAllFiles"
            :disabled="store.processing || store.files.filter(f => f.status === 'pending').length === 0"
          >
            {{ store.processing ? "处理中..." : "开始处理" }}
          </button>
        </div>
      </div>

      <ProgressBar v-if="store.processing" />
      <FileList />
    </main>

    <LogPanel />
  </div>
</template>

<style>
:root {
  --bg: #0f0f0f;
  --bg-card: #1a1a1a;
  --bg-hover: #252525;
  --border: #333;
  --text: #e0e0e0;
  --text-dim: #888;
  --accent: #4a9eff;
  --accent-hover: #3a8eef;
  --success: #4caf50;
  --error: #f44336;
  --warning: #ff9800;
}

body {
  background: var(--bg);
  color: var(--text);
}

.app {
  min-height: 100vh;
  display: flex;
  flex-direction: column;
}

.header {
  padding: 16px 24px;
  border-bottom: 1px solid var(--border);
  display: flex;
  align-items: center;
  gap: 16px;
}

.header h1 {
  font-size: 18px;
  font-weight: 600;
}

.subtitle {
  color: var(--text-dim);
  font-size: 13px;
}

.header-actions {
  margin-left: auto;
}

.main {
  flex: 1;
  padding: 16px 24px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  overflow: hidden;
}

.toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 0;
}

.file-count {
  color: var(--text-dim);
  font-size: 13px;
}

.toolbar-actions {
  display: flex;
  gap: 8px;
}

.btn {
  padding: 6px 14px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--bg-card);
  color: var(--text);
  font-size: 13px;
  cursor: pointer;
  transition: all 0.15s;
}

.btn:hover:not(:disabled) {
  background: var(--bg-hover);
}

.btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.btn-primary {
  background: var(--accent);
  border-color: var(--accent);
  color: #fff;
  font-weight: 500;
}

.btn-primary:hover:not(:disabled) {
  background: var(--accent-hover);
}

.btn-settings {
  background: transparent;
}

.btn-secondary {
  background: transparent;
}
</style>
