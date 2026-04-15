<script setup lang="ts">
import { store } from "../stores/fileStore";
</script>

<template>
  <div class="log-panel" v-if="store.logs.length > 0">
    <div class="log-header">
      <span class="log-title">日志</span>
      <button class="btn-clear-log" @click="store.logs = []">清除</button>
    </div>
    <div class="log-content">
      <div v-for="(log, i) in store.logs" :key="i" class="log-entry">
        {{ log }}
      </div>
    </div>
  </div>
</template>

<style scoped>
.log-panel {
  border-top: 1px solid var(--border);
  max-height: 150px;
  display: flex;
  flex-direction: column;
}

.log-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 6px 24px;
  background: var(--bg-card);
  border-bottom: 1px solid var(--border);
}

.log-title {
  font-size: 12px;
  color: var(--text-dim);
  text-transform: uppercase;
}

.btn-clear-log {
  background: none;
  border: none;
  color: var(--text-dim);
  font-size: 11px;
  cursor: pointer;
  padding: 2px 8px;
}

.btn-clear-log:hover {
  color: var(--text);
}

.log-content {
  flex: 1;
  overflow-y: auto;
  padding: 4px 24px;
  background: var(--bg);
}

.log-entry {
  font-size: 11px;
  font-family: 'Consolas', 'Monaco', monospace;
  color: var(--text-dim);
  padding: 1px 0;
  line-height: 1.5;
}
</style>
