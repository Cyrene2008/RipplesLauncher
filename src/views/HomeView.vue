<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import {
  FluentButton,
  FluentComboBox,
  FluentIcon,
  FluentInfoBar,
} from 'vue-fluent-widgets'
import { useAccountStore } from '@/stores/account'
import { useAppStore } from '@/stores/app'
import { useSettingsStore } from '@/stores/settings'

const app = useAppStore()
const account = useAccountStore()
const settings = useSettingsStore()
const router = useRouter()

const active = computed(() => app.activeInstance)
const instanceItems = computed(() =>
  app.instances.map((item) => ({ label: item.name, value: item.id })),
)
const selectedId = computed({
  get: () => app.activeInstanceId,
  set: (value: string) => app.setActiveInstance(value),
})

const microsoftProfile = computed(() =>
  settings.accountMode === 'microsoft' ? account.state.account : null,
)
const microsoftConnected = computed(
  () => settings.accountMode === 'microsoft' && account.state.connected,
)
const displayName = computed(() => {
  if (microsoftProfile.value) return microsoftProfile.value.name
  if (settings.accountMode === 'microsoft') return '还没有登录'
  return settings.offlineUsername || 'Ripple'
})
const accountNote = computed(() => {
  if (settings.accountMode === 'microsoft') {
    return microsoftConnected.value ? '微软正版 · 已登录' : '去账号页把门推开'
  }
  return '离线档案 · 只在这台电脑上'
})
const accountInitial = computed(() =>
  (microsoftProfile.value?.name || settings.offlineUsername || 'R').slice(0, 1).toUpperCase(),
)
const skinUrl = computed(() => microsoftProfile.value?.skinUrl || '')

const launchLabel = computed(() => {
  if (app.launchState === 'preparing') return '人家在整理行囊……'
  if (app.launchState === 'launching') return '门正在打开……'
  if (app.launchState === 'canceling') return '正在停下……'
  if (app.launchState === 'running') return '故事正在发生'
  if (app.launchState === 'error') return '再轻轻推一次'
  return '出发吧'
})

const launchDisabled = computed(
  () =>
    !active.value ||
    !settings.javaPath ||
    app.launchState === 'preparing' ||
    app.launchState === 'launching' ||
    app.launchState === 'running' ||
    app.launchState === 'canceling',
)

function launch(): void {
  void app.launchActive()
}

function cancel(): void {
  void app.cancelLaunch()
}

function openAccount(): void {
  void router.push('/account')
}

function openInstances(): void {
  void router.push('/instances')
}

function openLogs(): void {
  void router.push('/logs')
}

function openCurrent(): void {
  if (active.value) {
    void router.push({ name: 'instance-detail', params: { id: active.value.id } })
  }
}

onMounted(() => {
  void account.refresh()
})
</script>

<template>
  <div class="launch-page">
    <aside class="launch-panel">
      <button type="button" class="account-row" @click="openAccount">
        <span class="launch-avatar">
          <img v-if="skinUrl" :src="skinUrl" alt="" />
          <span v-else>{{ accountInitial }}</span>
        </span>
        <span class="account-copy">
          <strong>{{ displayName }}</strong>
          <span>{{ accountNote }}</span>
        </span>
        <FluentIcon icon="chevron-right-20-regular" :width="15" class="account-arrow" />
      </button>

      <div class="launch-divider" />

      <div class="launch-label">当前世界</div>
      <FluentComboBox
        v-model="selectedId"
        :items="instanceItems"
        placeholder="先选一个想去的世界"
      />

      <template v-if="active">
        <div class="launch-version">{{ active.name }}</div>
        <div class="launch-meta">
          <span>{{ active.version }}</span>
          <span>{{ active.loader }}</span>
          <span>{{ active.modCount }} 个 Mod</span>
        </div>
      </template>
      <div v-else class="launch-empty">还没有找到本地世界。去「世界」页添加一个吧。</div>

      <FluentInfoBar
        v-if="app.lastError"
        severity="error"
        title="这一步没有站稳……"
        :message="app.lastError"
        :closable="false"
        class="launch-error"
      />

      <div class="launch-actions">
        <FluentButton
          v-if="['preparing', 'launching', 'running'].includes(app.launchState)"
          variant="secondary"
          class="launch-button"
          @click="cancel"
        >
          <FluentIcon icon="stop-20-regular" :width="16" />
          先停下
        </FluentButton>
        <FluentButton
          v-else
          variant="primary"
          class="launch-button"
          :disabled="launchDisabled"
          @click="launch"
        >
          <FluentIcon icon="play-20-regular" :width="16" />
          {{ launchLabel }}
        </FluentButton>

        <div class="launch-secondary">
          <button type="button" class="launch-link" @click="openCurrent">世界详情</button>
          <span class="launch-dot">·</span>
          <button type="button" class="launch-link" @click="openInstances">整理世界</button>
          <span class="launch-dot">·</span>
          <button type="button" class="launch-link" @click="openLogs">看看心跳</button>
        </div>
      </div>

      <div class="launch-foot">
        <span class="launch-java">{{ app.javaSummary }}</span>
        <span>{{ app.instances.length }} 个本地世界</span>
      </div>
    </aside>

    <section class="launch-canvas">
      <div class="canvas-kicker">RIPPLES LAUNCHER</div>
      <h1>把故事留在本地，<br />把明天交还给你。</h1>
      <p>人家只碰你电脑里的世界。选好版本，剩下的路交给你。</p>
      <div v-if="active" class="canvas-world">
        <span>这次要去</span>
        <strong>{{ active.name }}</strong>
      </div>
    </section>
  </div>
</template>

<style scoped>
.launch-page {
  height: 100%;
  min-height: 0;
  overflow-y: auto;
  display: flex;
  align-items: stretch;
  gap: 22px;
  padding: 26px 30px;
}

.launch-panel {
  width: 380px;
  flex: 0 0 380px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 22px;
  border: 1px solid var(--border-subtle);
  border-radius: 18px;
  background: color-mix(in srgb, var(--bg-card-solid) 82%, transparent);
  box-shadow: var(--shadow-8);
  backdrop-filter: blur(22px);
  align-self: flex-start;
  max-height: 100%;
  overflow-y: auto;
}

.account-row {
  display: flex;
  align-items: center;
  gap: 11px;
  width: 100%;
  padding: 0;
  border: 0;
  background: transparent;
  text-align: left;
  cursor: pointer;
}

.launch-avatar {
  width: 40px;
  height: 40px;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border-radius: 12px;
  background: linear-gradient(145deg, var(--accent), color-mix(in srgb, var(--accent) 42%, #ffd4e8));
  color: #fff;
  font-size: 17px;
  font-weight: 700;
}

.launch-avatar img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  image-rendering: pixelated;
}

.account-copy {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.account-copy strong {
  color: var(--text-primary);
  font-size: 14px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.account-copy span {
  color: var(--text-muted);
  font-size: 10.5px;
}

.account-arrow {
  margin-left: auto;
  color: var(--text-muted);
}

.launch-divider {
  height: 1px;
  background: var(--border-subtle);
  margin: 2px 0;
}

.launch-label {
  color: var(--text-muted);
  font-size: 10px;
  font-weight: 650;
  letter-spacing: 0.08em;
}

.launch-version {
  margin-top: 2px;
  color: var(--text-primary);
  font-size: 20px;
  font-weight: 650;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.launch-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.launch-meta span {
  padding: 3px 7px;
  border-radius: 999px;
  background: var(--bg-hover);
  color: var(--text-muted);
  font-size: 10px;
}

.launch-empty {
  padding: 12px;
  border: 1px dashed var(--border-strong);
  border-radius: 10px;
  color: var(--text-muted);
  font-size: 11px;
  line-height: 1.7;
}

.launch-error {
  margin: 2px 0;
}

.launch-actions {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-top: 8px;
}

.launch-button {
  width: 100%;
  min-height: 42px;
  font-size: 13px;
}

.launch-secondary {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  color: var(--text-muted);
  font-size: 10px;
}

.launch-link {
  padding: 2px;
  border: 0;
  background: transparent;
  color: var(--text-muted);
  font-size: 10px;
  cursor: pointer;
}

.launch-link:hover {
  color: var(--accent);
}

.launch-dot {
  opacity: 0.4;
}

.launch-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-top: auto;
  padding-top: 12px;
  border-top: 1px solid var(--border-subtle);
  color: var(--text-muted);
  font-size: 9.5px;
}

.launch-java {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.launch-canvas {
  flex: 1;
  min-width: 0;
  align-self: flex-start;
  padding: 8vh 4vw 4vw;
  color: var(--text-primary);
}

.canvas-kicker {
  color: var(--accent);
  font-size: 10px;
  font-weight: 650;
  letter-spacing: 0.18em;
}

.launch-canvas h1 {
  margin: 14px 0 12px;
  font-size: clamp(30px, 4vw, 54px);
  line-height: 1.18;
  font-weight: 700;
  letter-spacing: -0.035em;
  text-shadow: 0 2px 18px color-mix(in srgb, var(--bg-base) 65%, transparent);
}

.launch-canvas p {
  max-width: 420px;
  color: var(--text-secondary);
  font-size: 12.5px;
  line-height: 1.8;
}

.canvas-world {
  display: inline-flex;
  align-items: baseline;
  gap: 8px;
  margin-top: 28px;
  padding: 10px 14px;
  border: 1px solid var(--border-subtle);
  border-radius: 10px;
  background: color-mix(in srgb, var(--bg-card-solid) 52%, transparent);
  backdrop-filter: blur(14px);
}

.canvas-world span {
  color: var(--text-muted);
  font-size: 10px;
}

.canvas-world strong {
  font-size: 14px;
}

@media (max-width: 900px) {
  .launch-page {
    padding: 18px;
  }

  .launch-panel {
    width: 100%;
    flex-basis: auto;
  }

  .launch-canvas {
    display: none;
  }
}
</style>
