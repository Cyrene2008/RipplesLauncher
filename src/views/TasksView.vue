<script setup lang="ts">
import { FluentButton, FluentCard, FluentEmptyState } from 'vue-fluent-widgets'
import { useTasksStore, type TaskStatus } from '@/stores/tasks'

const tasks = useTasksStore()

function statusLabel(status: TaskStatus): string {
  if (status === 'running') return '正在做'
  if (status === 'done') return '做好了'
  if (status === 'error') return '遇到阻力'
  return '停下了'
}

function formatTime(timestamp: number): string {
  return new Date(timestamp).toLocaleTimeString('zh-CN', {
    hour: '2-digit',
    minute: '2-digit',
  })
}
</script>

<template>
  <div class="page page-narrow">
    <div class="page-heading">
      <div>
        <h1>任务</h1>
        <p>人家把正在做的事都放在这里，做完的会慢慢退场。</p>
      </div>
      <div class="page-heading-actions">
        <FluentButton
          v-if="tasks.hasFinished"
          variant="secondary"
          @click="tasks.clearFinished()"
        >
          清理已完成
        </FluentButton>
      </div>
    </div>

    <div v-if="tasks.recent.length" class="task-list">
      <FluentCard v-for="task in tasks.recent" :key="task.id" class="task-card">
        <div class="task-head">
          <div class="task-heading">
            <div class="task-title">{{ task.title }}</div>
            <div class="task-detail">{{ task.detail }}</div>
          </div>
          <span class="rl-chip" :class="{ accent: task.status === 'running' }">
            {{ statusLabel(task.status) }}
          </span>
        </div>

        <div class="task-progress">
          <div
            class="task-progress-fill"
            :class="{ error: task.status === 'error' }"
            :style="{ width: `${task.progress}%` }"
          />
        </div>

        <div class="task-steps">
          <div
            v-for="step in task.steps"
            :key="step.label"
            class="task-step"
            :class="step.status"
          >
            <span class="step-dot" />
            {{ step.label }}
          </div>
        </div>

        <div v-if="task.error" class="task-error">{{ task.error }}</div>
        <div class="task-foot">
          {{ formatTime(task.createdAt) }}
          <span v-if="task.status === 'done'"> · 已经收好</span>
        </div>
      </FluentCard>
    </div>

    <FluentCard v-else class="task-empty">
      <FluentEmptyState
        icon="task-list-20-regular"
        title="还没有正在做的事"
        description="扫描世界、整理模组或把世界放进回收站时，这里会留下它们的脚步。"
      />
    </FluentCard>
  </div>
</template>

<style scoped>
.task-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.task-card {
  padding: 16px 18px;
}

.task-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.task-heading {
  min-width: 0;
}

.task-title {
  font-size: 13.5px;
  font-weight: 600;
  color: var(--text-primary);
}

.task-detail {
  margin-top: 2px;
  font-size: 10.5px;
  color: var(--text-muted);
}

.task-progress {
  height: 6px;
  margin: 14px 0 10px;
  border-radius: 999px;
  background: var(--bg-code);
  overflow: hidden;
}

.task-progress-fill {
  height: 100%;
  border-radius: inherit;
  background: linear-gradient(90deg, var(--accent), color-mix(in srgb, var(--accent) 55%, #ffd4e8));
  transition: width 0.25s ease;
}

.task-progress-fill.error {
  background: #c42b1c;
}

.task-steps {
  display: flex;
  align-items: center;
  gap: 14px;
  flex-wrap: wrap;
}

.task-step {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 10.5px;
  color: var(--text-muted);
}

.step-dot {
  width: 6px;
  height: 6px;
  border-radius: 999px;
  background: var(--border-strong);
}

.task-step.running {
  color: var(--accent);
}

.task-step.running .step-dot {
  background: var(--accent);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 12%, transparent);
  animation: pulse 1.8s ease-in-out infinite;
}

.task-step.done {
  color: #3fbf8a;
}

.task-step.done .step-dot {
  background: #3fbf8a;
}

.task-step.error {
  color: #c42b1c;
}

.task-step.error .step-dot {
  background: #c42b1c;
}

.task-error {
  margin-top: 10px;
  padding: 8px 10px;
  border-radius: 8px;
  background: rgba(196, 43, 28, 0.045);
  border: 1px solid rgba(196, 43, 28, 0.14);
  color: #a52a1c;
  font-size: 10.5px;
  line-height: 1.6;
}

.task-foot {
  margin-top: 12px;
  padding-top: 8px;
  border-top: 1px solid var(--border-subtle);
  font-size: 10px;
  color: var(--text-muted);
}

.task-empty {
  padding: 18px;
}

@keyframes pulse {
  0%, 100% { transform: scale(1); opacity: 1; }
  50% { transform: scale(0.82); opacity: 0.65; }
}
</style>
