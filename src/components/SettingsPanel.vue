<script setup lang="ts">
import { store } from "../stores/fileStore";
</script>

<template>
  <div class="settings-panel">
    <h3>处理设置</h3>
    <div class="settings-grid">
      <label class="setting-item">
        <input type="checkbox" v-model="store.config.strip_metadata" />
        <div>
          <span class="setting-name">清除元数据</span>
          <span class="setting-desc">移除 EXIF/XMP/IPTC/ICC 等所有元数据</span>
        </div>
      </label>

      <label class="setting-item">
        <input type="checkbox" v-model="store.config.append_trailing_bytes" />
        <div>
          <span class="setting-name">追加随机尾部字节</span>
          <span class="setting-desc">在文件末尾添加随机数据以改变哈希</span>
        </div>
      </label>

      <label class="setting-item">
        <input type="checkbox" v-model="store.config.modify_container_padding" />
        <div>
          <span class="setting-name">修改容器填充</span>
          <span class="setting-desc">随机化 free/JUNK/Void 等填充区域</span>
        </div>
      </label>

      <label class="setting-item">
        <input type="checkbox" v-model="store.config.randomize_timestamps" />
        <div>
          <span class="setting-name">随机化时间戳</span>
          <span class="setting-desc">随机化文件的创建/修改/访问时间</span>
        </div>
      </label>

      <label class="setting-item">
        <input type="checkbox" v-model="store.config.modify_comment_fields" />
        <div>
          <span class="setting-name">修改注释字段</span>
          <span class="setting-desc">添加随机注释段以改变文件结构</span>
        </div>
      </label>

      <label class="setting-item">
        <input type="checkbox" v-model="store.config.verify_hash_change" />
        <div>
          <span class="setting-name">验证哈希变化</span>
          <span class="setting-desc">处理前后计算并对比 MD5/SHA-1/SHA-256/CRC32</span>
        </div>
      </label>
    </div>

    <div class="trailing-bytes-config" v-if="store.config.append_trailing_bytes">
      <label class="range-label">
        尾部字节范围:
        <input type="number" v-model.number="store.config.trailing_bytes_min" min="1" max="1024" class="num-input" />
        ~
        <input type="number" v-model.number="store.config.trailing_bytes_max" min="1" max="1024" class="num-input" />
        bytes
      </label>
    </div>
  </div>
</template>

<style scoped>
.settings-panel {
  background: var(--bg-card);
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 16px 20px;
  margin: 0 24px;
}

.settings-panel h3 {
  font-size: 14px;
  margin-bottom: 12px;
  color: var(--text);
}

.settings-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}

.setting-item {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  padding: 6px 8px;
  border-radius: 6px;
  cursor: pointer;
  transition: background 0.1s;
}

.setting-item:hover {
  background: var(--bg-hover);
}

.setting-item input[type="checkbox"] {
  margin-top: 2px;
  accent-color: var(--accent);
}

.setting-name {
  display: block;
  font-size: 13px;
  color: var(--text);
}

.setting-desc {
  display: block;
  font-size: 11px;
  color: var(--text-dim);
  margin-top: 1px;
}

.trailing-bytes-config {
  margin-top: 12px;
  padding-top: 12px;
  border-top: 1px solid var(--border);
}

.range-label {
  font-size: 13px;
  color: var(--text-dim);
  display: flex;
  align-items: center;
  gap: 6px;
}

.num-input {
  width: 60px;
  padding: 3px 6px;
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 4px;
  color: var(--text);
  font-size: 13px;
  text-align: center;
}
</style>
