<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { FluentButton, FluentCard, FluentIcon } from 'vue-fluent-widgets'
import { useDownloadStore, type DownloadTaskState } from '@/stores/download'

const downloads = useDownloadStore()
const router = useRouter()

const allTasks = computed(() => Object.values(downloads.tasks))
const activeTasks = computed(() =>
  allTasks.value.filter((task) => !['done', 'error', 'canceled'].includes(task.status)),
)
const finishedTasks = computed(() =>
  allTasks.value.filter((task) => ['done', 'error', 'canceled'].includes(task.status)),
)

function percent(task: DownloadTaskState): number {
  if (!task.totalBytes) return 0
  return Math.min(100, (task.doneBytes / task.totalBytes) * 100)
}

function formatBytes(value: number): string {
  if (!value) return '0 B'
  if (value >= 1024 * 1024 * 1024) return `${(value / 1024 / 1024 / 1024).toFixed(1)} GB`
  if (value >= 1024 * 1024) return `${(value / 1024 / 1024).toFixed(1)} MB`
  if (value >= 1024) return `${(value / 1024).toFixed(0)} KB`
  return `${value} B`
}

function statusLabel(task: DownloadTaskState): string {
  if (task.status === 'done') return '已经收好'
  if (task.status === 'error') return '没有完成'
  if (task.status === 'canceled') return '已经停下'
  return task.label || '正在准备'
}

function statusTone(task: DownloadTaskState): string {
  if (task.status === 'done') return 'done'
  if (task.status === 'error') return 'error'
  if (task.status === 'canceled') return 'muted'
  return 'active'
}
</script>

<template>
  <div class="page page-narrow downloads-page">
    <div class="page-heading">
      <div>
        <div class="downloads-eyebrow">DOWNLOADS · 下载列表</div>
        <h1>下载列表</h1>
        <p>所有的行囊都集中在这里；正在走的、走完的、停下的，各有自己的位置。</p>
      </div>
      <div class="page-heading-actions">
        <FluentButton variant="secondary" @click="router.push('/download')">
          <FluentIcon icon="add-20-regular" :width="15" />
          去下载
        </FluentButton>
        <FluentButton
          v-if="finishedTasks.length"
          variant="subtle"
          @click="downloads.clearFinished()"
        >
          清理已结束
        </FluentButton>
      </div>
    </div>

    <section class="downloads-section">
      <div class="section-head">
        <span>正在下载</span>
        <span class="section-count">{{ activeTasks.length }}</span>
      </div>

      <div v-if="activeTasks.length" class="task-list">
        <FluentCard v-for="task in activeTasks" :key="task.taskId" class="download-card">
          <div class="download-head">
            <div class="download-title">
              <strong>{{ task.versionId }}</strong>
              <span>{{ statusLabel(task) }}</span>
            </div>
            <FluentButton variant="subtle" size="sm" @click="downloads.cancel(task.taskId)">
              停下
            </FluentButton>
          </div>
          <div class="progress-track">
            <div class="progress-fill" :style="{ width: `${percent(task)}%` }" />
          </div>
          <div class="download-meta">
            <span>{{ formatBytes(task.doneBytes) }} / {{ formatBytes(task.totalBytes) }}</span>
            <span>{{ task.doneFiles }} / {{ task.totalFiles }} 个文件</span>
          </div>
        </FluentCard>
      </div>

      <FluentCard v-else class="downloads-empty">
        <FluentIcon icon="arrow-download-20-regular" :width="26" />
        <strong>现在没有正在走的行囊</strong>
        <span>去「下载」页挑一个版本或模组，人家会把它带到这里。</span>
      </FluentCard>
    </section>

    <section v-if="finishedTasks.length" class="downloads-section">
      <div class="section-head">
        <span>已经结束</span>
        <span class="section-count">{{ finishedTasks.length }}</span>
      </div>
      <div class="finished-list">
        <div
          v-for="task in finishedTasks"
          :key="task.taskId"
          class="finished-row"
          :class="statusTone(task)"
        >
          <span class="finished-dot" />
          <span class="finished-name">{{ task.versionId }}</span>
          <span class="finished-status">{{ statusLabel(task) }}</span>
          <span class="finished-size">{{ formatBytes(task.totalBytes) }}</span>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.downloads-page {
  display: flex;
  flex-direction: column;
  gap: 22px;
}

.downloads-eyebrow {
  color: var(--accent);
  font-size: 10px;
  font-weight: 650;
  letter-spacing: 0.16em;
}

.downloads-section {
  display: flex;
  flex-direction: column;
  gap: 9px;
}

.section-head {
  display: flex;
  align-items: center;
  gap: 8px;
  color: var(--text-secondary);
  font-size: 11px;
  font-weight: 600;
}

.section-count {
  min-width: 20px;
  height: 18px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0 6px;
  border-radius: 999px;
  background: var(--bg-hover);
  color: var(--text-muted);
  font-size: 9.5px;
}

.task-list {
  display: flex;
  flex-direction: column;
  gap: 9px;
}

.download-card {
  padding: 16px 18px;
}

.download-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.download-title {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.download-title strong {
  color: var(--text-primary);
  font-size: 13px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.download-title span {
  color: var(--text-muted);
  font-size: 10px;
}

.progress-track {
  height: 6px;
  margin: 13px 0 8px;
  border-radius: 999px;
  background: var(--bg-code);
  overflow: hidden;
}

.progress-fill {
  height: 100%;
  border-radius: inherit;
  background: linear-gradient(
    90deg,
    var(--accent),
    color-mix(in srgb, var(--accent) 55%, #ffd4e8)
  );
  transition: width 0.25s ease;
}

.download-meta {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  color: var(--text-muted);
  font-size: 9.5px;
}

.downloads-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 7px;
  padding: 34px 20px;
  color: var(--text-muted);
  text-align: center;
}

.downloads-empty strong {
  color: var(--text-secondary);
  font-size: 13px;
}

.downloads-empty span {
  font-size: 10.5px;
}

.finished-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.finished-row {
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 9px 12px;
  border-radius: 8px;
  color: var(--text-muted);
  font-size: 10.5px;
}

.finished-row:hover {
  background: var(--bg-hover);
}

.finished-dot {
  width: 6px;
  height: 6px;
  flex-shrink: 0;
  border-radius: 999px;
  background: var(--text-muted);
}

.finished-row.done .finished-dot {
  background: #3fbf8a;
}

.finished-row.error .finished-dot {
  background: #c42b1c;
}

.finished-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text-secondary);
}

.finished-size {
  flex-shrink: 0;
  font-size: 9.5px;
}

@media (max-width: 720px) {
  .page-heading-actions {
    width: 100%;
    justify-content: flex-start;
  }
}
</style>
