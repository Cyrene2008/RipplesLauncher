<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import {
  FluentButton,
  FluentCard,
  FluentComboBox,
  FluentEmptyState,
  FluentIcon,
  FluentInfoBar,
  FluentToggleSwitch,
} from 'vue-fluent-widgets'
import { bridge } from '@/lib/bridge'
import { analyzeLog } from '@/lib/log-analysis'
import { useAppStore } from '@/stores/app'
import type { CrashReport, LogTail } from '@/types'

const app = useAppStore()

const selectedId = ref('')
const log = ref<LogTail | null>(null)
const loading = ref(false)
const error = ref('')
const crashReport = ref<CrashReport | null>(null)
const crashLoading = ref(false)
const crashError = ref('')
const autoRefresh = ref(true)
const copied = ref(false)
let timer: number | undefined

const instanceItems = computed(() =>
  app.instances.map((item) => ({
    label: item.name,
    value: item.id,
  })),
)

const selectedInstance = computed(
  () => app.instances.find((item) => item.id === selectedId.value) ?? null,
)

const logLineCount = computed(() => log.value?.lines.length ?? 0)
const findings = computed(() => (log.value ? analyzeLog(log.value.lines) : []))
const crashFindings = computed(() =>
  crashReport.value ? analyzeLog(crashReport.value.lines) : [],
)

async function load(): Promise<void> {
  if (!selectedInstance.value) {
    log.value = null
    return
  }
  loading.value = true
  error.value = ''
  try {
    log.value = await bridge.readLogTail(
      selectedInstance.value.contentDir || selectedInstance.value.gameDir,
    )
  } catch (reason) {
    error.value = reason instanceof Error ? reason.message : String(reason)
  } finally {
    loading.value = false
  }
}

function stopTimer(): void {
  if (timer) {
    window.clearInterval(timer)
    timer = undefined
  }
}

function syncTimer(): void {
  stopTimer()
  if (autoRefresh.value && selectedInstance.value) {
    timer = window.setInterval(() => {
      if (!loading.value) void load()
    }, 4000)
  }
}

watch([selectedId, autoRefresh], () => {
  crashReport.value = null
  crashError.value = ''
  void load()
  syncTimer()
})

watch(
  () => app.activeInstanceId,
  (id) => {
    if (!selectedId.value && id) selectedId.value = id
  },
  { immediate: true },
)

watch(
  () => app.instances,
  (items) => {
    if (!selectedId.value && items.length) selectedId.value = items[0].id
  },
  { immediate: true },
)

onMounted(() => {
  selectedId.value = app.activeInstanceId || app.instances[0]?.id || ''
  void load()
  syncTimer()
  window.addEventListener('ripples:refresh-log', refreshFromHotkey)
})

onUnmounted(() => {
  window.removeEventListener('ripples:refresh-log', refreshFromHotkey)
  stopTimer()
})

function refreshFromHotkey(): void {
  void load()
}

function reveal(): void {
  if (!selectedInstance.value) return
  void bridge.revealPath(
    `${selectedInstance.value.contentDir || selectedInstance.value.gameDir}\\logs`,
  )
}

async function copyLog(): Promise<void> {
  if (!log.value) return
  try {
    await navigator.clipboard.writeText(log.value.lines.join('\n'))
    copied.value = true
    window.setTimeout(() => {
      copied.value = false
    }, 1600)
  } catch {
    error.value = '人家想把这页抄下来，可是剪贴板没有接住……'
  }
}

async function loadCrashReport(): Promise<void> {
  if (!selectedInstance.value || crashLoading.value) return
  crashLoading.value = true
  crashError.value = ''
  try {
    const report = await bridge.readLatestCrashReport(
      selectedInstance.value.contentDir || selectedInstance.value.gameDir,
    )
    if (!report) {
      crashReport.value = null
      crashError.value = '人家没有找到崩溃报告……也许这次世界没有跌倒得那么重。'
      return
    }
    crashReport.value = report
  } catch (reason) {
    crashError.value = reason instanceof Error ? reason.message : String(reason)
  } finally {
    crashLoading.value = false
  }
}
</script>

<template>
  <div class="page page-narrow">
    <div class="page-heading">
      <div>
        <h1>心跳</h1>
        <p>世界会把自己的心跳写在这里。人家陪你一起听。</p>
      </div>
      <div class="page-heading-actions">
        <FluentButton variant="secondary" @click="reveal">
          <FluentIcon icon="folder-20-regular" :width="16" />
          去看看
        </FluentButton>
        <FluentButton variant="secondary" :disabled="crashLoading" @click="loadCrashReport">
          <FluentIcon icon="warning-20-regular" :width="16" />
          {{ crashLoading ? '正在读……' : '看看崩溃报告' }}
        </FluentButton>
        <FluentButton variant="primary" @click="load">
          <FluentIcon icon="arrow-clockwise-20-regular" :width="16" />
          再听一遍
        </FluentButton>
      </div>
    </div>

    <FluentInfoBar
      v-if="error"
      severity="error"
      title="这一页没有读出来……"
      :message="error"
      :closable="false"
      class="log-alert"
    />

    <FluentInfoBar
      v-if="crashError"
      severity="info"
      title="人家没有找到那份报告"
      :message="crashError"
      :closable="true"
      class="log-alert"
      @close="crashError = ''"
    />

    <FluentCard class="log-controls">
      <div class="control-main">
        <FluentComboBox
          v-model="selectedId"
          :items="instanceItems"
          label="想听哪个世界的心跳？"
          placeholder="先选一个世界吧"
          class="log-picker"
        />
        <FluentToggleSwitch
          v-model="autoRefresh"
          label="跟着它一起呼吸"
        />
      </div>
      <div class="control-meta">
        <span class="rl-chip" :class="{ accent: autoRefresh }">
          {{ autoRefresh ? '每 4 秒轻轻听一次' : '安静地停在这里' }}
        </span>
        <span class="log-count">{{ logLineCount }} 行心跳</span>
      </div>
    </FluentCard>

    <FluentCard v-if="selectedInstance && log" class="log-card">
      <div class="log-head">        <div class="log-path">
          <FluentIcon icon="document-text-20-regular" :width="16" />
          <span class="rl-mono">{{ log.path }}</span>
        </div>
        <div class="log-actions">
          <span v-if="log.truncated" class="rl-chip">只翻了最后几页</span>
          <FluentButton variant="subtle" size="sm" @click="copyLog">
            <FluentIcon :icon="copied ? 'checkmark-16-regular' : 'copy-16-regular'" :width="14" />
            {{ copied ? '已经收好了' : '抄下这一页' }}
          </FluentButton>
        </div>
      </div>
      <pre v-if="log.lines.length" class="log-viewer"><code>{{ log.lines.join('\n') }}</code></pre>
      <div v-else class="log-blank">
        <FluentIcon icon="document-text-20-regular" :width="28" />
        <p>这一页还是空的……启动一次游戏，故事就会在这里留下痕迹。</p>
      </div>
    </FluentCard>

    <FluentCard v-else class="log-empty-card">
      <FluentEmptyState
        icon="document-text-20-regular"
        :title="app.instances.length ? '人家正在翻开这一页……' : '还没有可以听的世界呢'"
        :description="
          app.instances.length
            ? '等世界把心跳写下来，人家就念给你听。'
            : '先去「世界」页找一个世界，好吗？'
        "
      />
    </FluentCard>

    <FluentCard v-if="crashReport" class="crash-card">
      <div class="crash-head">
        <div class="crash-title">
          <FluentIcon icon="warning-20-regular" :width="17" />
          最新崩溃报告
        </div>
        <span class="rl-chip">
          {{ crashReport.kind === 'crash-report' ? '崩溃报告' : 'latest.log' }}
        </span>
      </div>
      <div class="crash-path rl-mono">{{ crashReport.path }}</div>
      <div class="crash-actions">
        <FluentButton variant="subtle" size="sm" @click="bridge.revealPath(crashReport.path)">
          <FluentIcon icon="folder-20-regular" :width="14" />
          去看看
        </FluentButton>
      </div>
      <pre v-if="crashReport.lines.length" class="crash-viewer"><code>{{ crashReport.lines.slice(-160).join('\n') }}</code></pre>
      <div v-if="crashFindings.length" class="crash-findings">
        <div class="finding-list">
          <div
            v-for="finding in crashFindings"
            :key="`crash-${finding.id}`"
            class="finding-item"
            :class="finding.severity"
          >
            <div class="finding-icon">
              <FluentIcon
                :icon="finding.severity === 'error' ? 'dismiss-circle-20-regular' : 'warning-20-regular'"
                :width="16"
              />
            </div>
            <div class="finding-copy">
              <div class="finding-title-text">{{ finding.title }}</div>
              <div class="finding-detail">{{ finding.detail }}</div>
              <div class="finding-suggestion">{{ finding.suggestion }}</div>
            </div>
          </div>
        </div>
      </div>
    </FluentCard>

    <FluentCard v-if="findings.length" class="finding-card">
      <div class="finding-head">
        <div class="finding-title">
          <FluentIcon icon="chat-help-20-regular" :width="17" />
          人家听到的
        </div>
        <span class="rl-chip">{{ findings.length }} 条线索</span>
      </div>
      <div class="finding-list">
        <div
          v-for="finding in findings"
          :key="finding.id"
          class="finding-item"
          :class="finding.severity"
        >
          <div class="finding-icon">
            <FluentIcon
              :icon="finding.severity === 'error' ? 'dismiss-circle-20-regular' : 'warning-20-regular'"
              :width="16"
            />
          </div>
          <div class="finding-copy">
            <div class="finding-title-text">{{ finding.title }}</div>
            <div class="finding-detail">{{ finding.detail }}</div>
            <div class="finding-suggestion">{{ finding.suggestion }}</div>
          </div>
        </div>
      </div>
    </FluentCard>

    <div class="log-footnote">
      <FluentIcon icon="info-20-regular" :width="15" />
      这里只读本地 logs 文件夹里的 latest.log。涟漪不会把你的心跳送去别处。
    </div>
  </div>
</template>

<style scoped>
.log-alert {
  margin-bottom: 14px;
}

.log-controls {
  padding: 0;
}

.log-controls :deep(.fluent-card-content) {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 18px;
  padding: 16px 18px;
}

.control-main {
  display: flex;
  align-items: flex-end;
  gap: 22px;
  flex: 1;
  min-width: 0;
}

.log-picker {
  flex: 0 1 360px;
}

.control-meta {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 5px;
}

.log-count {
  font-size: 10.5px;
  color: var(--text-muted);
}

.log-card {
  margin-top: 14px;
  overflow: hidden;
}

.log-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 11px 14px;
  border-bottom: 1px solid var(--border-strong);
}

.log-path {
  display: flex;
  align-items: center;
  gap: 7px;
  min-width: 0;
  color: var(--text-muted);
  font-size: 10.5px;
}

.log-path span {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.log-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

.log-viewer,
.log-viewer code {
  color: var(--text-primary);
}

.log-viewer {
  margin: 0;
  padding: 16px 18px;
  max-height: 56vh;
  overflow: auto;
  background: color-mix(in srgb, var(--bg-code) 82%, transparent);
  color: var(--text-code);
  font-size: 11.5px;
  line-height: 1.75;
  white-space: pre-wrap;
  word-break: break-word;
  user-select: text;
}

.log-blank {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 9px;
  padding: 44px 20px;
  color: var(--text-muted);
  text-align: center;
}

.log-blank p {
  font-size: 12px;
}

.log-empty-card {
  margin-top: 14px;
  padding: 18px;
}

.crash-card {
  margin-top: 14px;
  padding: 16px 18px;
}

.crash-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.crash-title {
  display: flex;
  align-items: center;
  gap: 7px;
  font-size: 13px;
  font-weight: 600;
  color: var(--text-primary);
}

.crash-path {
  margin-top: 6px;
  font-size: 10.5px;
  color: var(--text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.crash-actions {
  display: flex;
  justify-content: flex-end;
  margin-top: 8px;
}

.crash-viewer {
  margin: 10px 0 0;
  padding: 12px 14px;
  max-height: 40vh;
  overflow: auto;
  border: 1px solid var(--border-subtle);
  border-radius: 8px;
  background: var(--bg-code);
  color: var(--text-primary);
  font-size: 10.5px;
  line-height: 1.65;
  white-space: pre-wrap;
  word-break: break-word;
  user-select: text;
}

.crash-findings {
  margin-top: 12px;
}

.finding-card {
  margin-top: 14px;
  padding: 18px;
}

.finding-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 12px;
}

.finding-title {
  display: flex;
  align-items: center;
  gap: 7px;
  font-size: 13px;
  font-weight: 600;
  color: var(--text-primary);
}

.finding-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.finding-item {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 10px 12px;
  border: 1px solid var(--border-subtle);
  border-radius: 9px;
  background: color-mix(in srgb, var(--accent) 4%, transparent);
}

.finding-item.error {
  border-color: rgba(196, 43, 28, 0.16);
  background: rgba(196, 43, 28, 0.035);
}

.finding-item.warning {
  border-color: rgba(199, 131, 34, 0.18);
  background: rgba(199, 131, 34, 0.045);
}

.finding-icon {
  width: 28px;
  height: 28px;
  border-radius: 8px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: color-mix(in srgb, var(--bg-card-solid) 78%, transparent);
  color: var(--accent);
  flex-shrink: 0;
}

.finding-item.error .finding-icon {
  color: #c42b1c;
}

.finding-item.warning .finding-icon {
  color: #c78322;
}

.finding-copy {
  min-width: 0;
}

.finding-title-text {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-primary);
}

.finding-detail {
  margin-top: 2px;
  font-size: 10.5px;
  line-height: 1.6;
  color: var(--text-muted);
}

.finding-suggestion {
  margin-top: 3px;
  font-size: 10.5px;
  line-height: 1.6;
  color: var(--text-secondary);
}

.log-footnote {
  display: flex;
  align-items: flex-start;
  gap: 7px;
  margin-top: 16px;
  color: var(--text-muted);
  font-size: 11px;
  line-height: 1.7;
}

@media (max-width: 900px) {
  .log-controls :deep(.fluent-card-content),
  .control-main {
    flex-direction: column;
    align-items: stretch;
  }

  .log-picker {
    flex-basis: auto;
  }

  .control-meta {
    align-items: flex-start;
  }
}
</style>
