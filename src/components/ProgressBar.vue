<script setup lang="ts">
import { computed } from "vue";
import { store } from "../stores/fileStore";

const percent = computed(() => {
  if (store.progress.total === 0) return 0;
  return Math.round((store.progress.current / store.progress.total) * 100);
});
</script>

<template>
  <div class="progress-bar-container">
    <div class="progress-info">
      <span>Processing {{ store.progress.current }} / {{ store.progress.total }}</span>
      <span>{{ percent }}%</span>
    </div>
    <div class="progress-track">
      <div class="progress-fill" :style="{ width: percent + '%' }"></div>
    </div>
  </div>
</template>

<style scoped>
.progress-bar-container {
  padding: 8px 0;
}

.progress-info {
  display: flex;
  justify-content: space-between;
  font-size: 12px;
  color: var(--text-dim);
  margin-bottom: 4px;
}

.progress-track {
  height: 4px;
  background: var(--border);
  border-radius: 2px;
  overflow: hidden;
}

.progress-fill {
  height: 100%;
  background: var(--accent);
  border-radius: 2px;
  transition: width 0.3s ease;
}
</style>
