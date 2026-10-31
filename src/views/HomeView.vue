<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import {
  FluentButton,
  FluentCard,
  FluentComboBox,
  FluentIcon,
  FluentInfoBar,
  FluentTextBox,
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
  app.instances.map((item) => ({
    label: item.name,
    value: item.id,
  })),
)

const selectedId = computed({
  get: () => app.activeInstanceId,
  set: (value: string) => app.setActiveInstance(value),
})

const launchLabel = computed(() => {
  if (app.launchState === 'preparing') return '人家在替你整理行囊……'
  if (app.launchState === 'launching') return '门正在轻轻打开……'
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

const ready = computed(() => Boolean(app.instances.length && settings.javaPath))
const readyLabel = computed(() => {
  if (!app.instances.length) return '本地优先 · 等待世界'
  if (!settings.javaPath) return '本地优先 · 等待 Java'
  return '本地优先 · 已就绪'
})

const stats = computed(() => [
  {
    label: '本地世界',
    value: String(app.instances.length),
    hint: '都在你自己的电脑里',
    icon: 'apps-list-20-regular',
  },
  {
    label: '已装模组',
    value: String(app.instances.reduce((sum, item) => sum + item.modCount, 0)),
    hint: '从各自的小抽屉里数出来的',
    icon: 'puzzle-piece-20-regular',
  },
  {
    label: '能开门的 Java',
    value: String(app.javaList.length),
    hint: app.javaSummary,
    icon: 'code-20-regular',
  },
  {
    label: '留给世界的内存',
    value: `${Math.round(settings.memoryMb / 1024)} GB`,
    hint: '想改的话，人家在习惯里等你',
    icon: 'ram-20-regular',
  },
])

const microsoftProfile = computed(() =>
  settings.accountMode === 'microsoft' ? account.state.account : null,
)
const microsoftConnected = computed(
  () => settings.accountMode === 'microsoft' && account.state.connected,
)
const displayName = computed(() => {
  if (microsoftProfile.value) return microsoftProfile.value.name
  if (settings.accountMode === 'microsoft') return '还没有登录微软账号'
  return settings.offlineUsername || 'Ripple'
})
const activeInitial = computed(() =>
  (microsoftProfile.value?.name || settings.offlineUsername || 'M').slice(0, 1).toUpperCase(),
)
const profileKicker = computed(() =>
  settings.accountMode === 'microsoft' ? '微软档案' : '本地档案',
)
const profileLabel = computed(() => {
  if (settings.accountMode !== 'microsoft') return '仅本地'
  if (microsoftConnected.value) return '微软正版'
  return microsoftProfile.value ? '需要重新登录' : '未登录'
})
const profileNote = computed(() => {
  if (settings.accountMode !== 'microsoft') return '离线启动时用这个名字呼唤你'
  if (microsoftConnected.value) return '这次启动会用微软账号和已校验的所有权'
  return microsoftProfile.value
    ? '微软档案还在，但这次会话需要重新登录'
    : '去账号页把门推开，或切回离线'
})
const skinUrl = computed(() => microsoftProfile.value?.skinUrl || '')

onMounted(() => {
  void account.refresh()
})

function relativeTime(seconds: number): string {
  if (!seconds) return '还没有留下痕迹'
  const diff = Math.max(0, Date.now() / 1000 - seconds)
  if (diff < 60) return '刚刚'
  if (diff < 3600) return `${Math.floor(diff / 60)} 分钟前`
  if (diff < 86400) return `${Math.floor(diff / 3600)} 小时前`
  return `${Math.floor(diff / 86400)} 天前`
}

function openInstance(id: string): void {
  void router.push({ name: 'instance-detail', params: { id } })
}

function launch(): void {
  void app.launchActive()
}

function cancel(): void {
  void app.cancelLaunch()
}
</script>

<template>
  <div class="page winui-home">
    <header class="home-header">
      <div class="home-heading">
        <div class="home-eyebrow">RIPPLES LAUNCHER · WINUI 3</div>
        <h1>启动</h1>
        <p>只照顾你电脑里的世界。人家把出发前的行囊理好，剩下的路，交给你。</p>
      </div>
      <div class="status-chip">
        <span class="status-chip-dot" :class="{ ready }" />
        {{ readyLabel }}
      </div>
    </header>

    <FluentInfoBar
      v-if="app.lastError"
      severity="error"
      title="有一圈涟漪没有接稳……"
      :message="app.lastError"
      :closable="false"
      class="home-alert"
    />

    <div class="home-layout">
      <main class="home-main">
        <FluentCard class="panel current-panel">
          <div class="panel-head">
            <div>
              <div class="panel-kicker">当前世界</div>
              <h2>{{ active?.name ?? '还没有选好要去的世界' }}</h2>
            </div>
            <span v-if="active" class="rl-chip accent">{{ active.loader }}</span>
            <span v-else class="rl-chip">待选择</span>
          </div>

          <FluentComboBox
            v-model="selectedId"
            :items="instanceItems"
            placeholder="想从哪个世界出发呢？"
          />

          <template v-if="active">
            <div class="fact-grid">
              <div class="fact">
                <span class="fact-label">版本</span>
                <span class="fact-value">{{ active.version }}</span>
              </div>
              <div class="fact">
                <span class="fact-label">加载器</span>
                <span class="fact-value">{{ active.loader }}</span>
              </div>
              <div class="fact">
                <span class="fact-label">模组</span>
                <span class="fact-value">{{ active.modCount }}</span>
              </div>
              <div class="fact">
                <span class="fact-label">上次有人来过</span>
                <span class="fact-value">{{ relativeTime(active.lastModified) }}</span>
              </div>
            </div>

            <div class="path-line">
              <FluentIcon icon="folder-20-regular" :width="15" />
              <span class="rl-mono">{{ active.gameDir }}</span>
            </div>

            <div class="launch-row">
              <FluentButton
                variant="primary"
                size="lg"
                :disabled="launchDisabled"
                class="launch-button"
                @click="launch"
              >
                <FluentIcon icon="play-20-filled" :width="18" />
                {{ launchLabel }}
              </FluentButton>
              <FluentButton
                v-if="app.launchState === 'running' || app.launchState === 'launching'"
                variant="secondary"
                @click="cancel"
              >
                <FluentIcon icon="stop-20-regular" :width="16" />
                先停下
              </FluentButton>
              <FluentButton
                v-else-if="app.launchState !== 'canceling'"
                variant="secondary"
                @click="router.push('/instances')"
              >
                <FluentIcon icon="apps-list-20-regular" :width="16" />
                整理世界
              </FluentButton>
            </div>

            <div
              v-if="app.launchState === 'running' || app.launchState === 'launching'"
              class="launch-progress"
            >
              <div class="launch-progress-head">
                <span>{{ app.launchStage || '世界正在醒来' }}</span>
                <span>{{ app.launchProgress }}%</span>
              </div>
              <div class="launch-progress-track">
                <div
                  class="launch-progress-fill"
                  :style="{ width: `${app.launchProgress}%` }"
                />
              </div>
            </div>
          </template>

          <div v-else class="empty-inline">
            <FluentIcon icon="layer-20-regular" :width="28" />
            <p>人家去本地目录里找找看……或者，你把一个已经安好的世界轻轻放进来，好吗？</p>
            <FluentButton variant="secondary" @click="router.push('/instances')">去看看世界</FluentButton>
          </div>

          <div v-if="!app.instances.length" class="hint-line">
            还没有发现世界呢……去
            <button class="text-link" type="button" @click="router.push('/instances')">世界页</button>
            找找看，或者把一个已经安好的 <span class="rl-mono">.minecraft</span> 轻轻放进来，好吗？
          </div>
          <div v-else-if="!settings.javaPath" class="hint-line">
            还没有找到能开门的 Java 呀……去
            <button class="text-link" type="button" @click="router.push('/settings')">习惯页</button>
            挑一个本机的 Java，人家再陪你出发。
          </div>
        </FluentCard>

        <div class="stats-grid">
          <FluentCard
            v-for="item in stats"
            :key="item.label"
            class="stat-card"
            hoverable
            :title="item.hint"
          >
            <div class="stat-icon">
              <FluentIcon :icon="item.icon" :width="19" />
            </div>
            <div class="stat-copy">
              <div class="stat-value">{{ item.value }}</div>
              <div class="stat-label">{{ item.label }}</div>
            </div>
          </FluentCard>
        </div>

        <FluentCard class="panel recent-panel">
          <div class="panel-head compact">
            <div>
              <div class="panel-kicker">最近经过</div>
              <h2>最近的世界</h2>
            </div>
            <FluentButton variant="subtle" size="sm" @click="router.push('/instances')">
              全部世界
              <FluentIcon icon="arrow-right-16-regular" :width="14" />
            </FluentButton>
          </div>

          <div v-if="app.instances.length" class="recent-list">
            <button
              v-for="instance in app.instances.slice(0, 3)"
              :key="instance.id"
              class="recent-item"
              type="button"
              @click="openInstance(instance.id)"
            >
              <span class="recent-icon">
                <FluentIcon icon="layer-20-regular" :width="18" />
              </span>
              <span class="recent-copy">
                <strong>{{ instance.name }}</strong>
                <small>{{ instance.version }} · {{ instance.loader }} · {{ instance.modCount }} 个模组</small>
              </span>
              <span class="recent-time">{{ relativeTime(instance.lastModified) }}</span>
              <FluentIcon icon="chevron-right-16-regular" :width="15" class="recent-chevron" />
            </button>
          </div>
          <div v-else class="recent-empty">
            这一页还是空的……等世界住进来，人家再把它们一一写上。
          </div>
        </FluentCard>
      </main>

      <aside class="home-side">
        <FluentCard class="panel dock-panel">
          <div class="dock-head">
            <span class="dock-kicker">启动台</span>
            <span class="rl-chip">{{ app.instances.length }} 个世界</span>
          </div>

          <div class="dock-world">
            <div class="dock-world-name">{{ active?.name ?? '还没有选中的世界' }}</div>
            <div class="dock-world-meta">
              {{ active ? `${active.version} · ${active.loader}` : '先去找一个世界吧' }}
            </div>
          </div>

          <FluentButton
            v-if="app.launchState === 'running' || app.launchState === 'launching'"
            variant="secondary"
            size="lg"
            class="dock-launch"
            @click="cancel"
          >
            <FluentIcon icon="stop-20-regular" :width="19" />
            先停下
          </FluentButton>
          <FluentButton
            v-else
            variant="primary"
            size="lg"
            :disabled="launchDisabled"
            class="dock-launch"
            @click="launch"
          >
            <FluentIcon icon="play-20-filled" :width="19" />
            {{ launchLabel }}
          </FluentButton>

          <div class="dock-actions">
            <button class="dock-action" type="button" @click="router.push('/instances')">
              <FluentIcon icon="apps-list-20-regular" :width="15" />
              整理世界
            </button>
            <button class="dock-action" type="button" @click="router.push('/logs')">
              <FluentIcon icon="document-text-20-regular" :width="15" />
              听听心跳
            </button>
            <button class="dock-action" type="button" @click="app.refreshInstances()">
              <FluentIcon icon="arrow-clockwise-20-regular" :width="15" />
              再找一遍
            </button>
          </div>

          <div class="dock-foot">人家只碰本地文件，不会替你带来游戏内容。</div>
        </FluentCard>

        <FluentCard class="panel profile-panel">
          <div class="panel-head compact">
            <div>
              <div class="panel-kicker">{{ profileKicker }}</div>
              <h2>只属于你的名字</h2>
            </div>
            <span class="rl-chip" :class="{ accent: microsoftConnected }">{{ profileLabel }}</span>
          </div>

          <div class="account-row">
            <div class="account-avatar">
              <img v-if="skinUrl" :src="skinUrl" alt="" />
              <span v-else>{{ activeInitial }}</span>
            </div>
            <div class="account-copy">
              <div class="account-name">{{ displayName }}</div>
              <div class="account-note">{{ profileNote }}</div>
            </div>
          </div>

          <FluentButton
            v-if="settings.accountMode === 'microsoft'"
            variant="secondary"
            @click="router.push({ name: 'account' })"
          >
            <FluentIcon icon="person-20-regular" :width="15" />
            管理微软账号
          </FluentButton>

          <FluentTextBox
            v-else
            v-model="settings.offlineUsername"
            placeholder="给自己取一个名字"
            description="这个名字只会留在这台电脑上，不会飘到任何服务器。"
          />
        </FluentCard>

        <FluentCard class="panel boundary-panel">
          <div class="boundary-icon">
            <FluentIcon icon="shield-checkmark-20-regular" :width="18" />
          </div>
          <div>
            <h3>涟漪的边界</h3>
            <p>
              不带来游戏本体、模组、材质、光影、数据包或整合包；只负责认路、整理和出发。
              更新的也只有涟漪自己。
            </p>
          </div>
        </FluentCard>
      </aside>
    </div>
  </div>
</template>

<style scoped>
.winui-home {
  max-width: 1200px;
  margin: 0 auto;
  padding-top: 18px;
}

.home-header {
  position: relative;
  text-align: center;
  padding: 14px 160px 26px;
}

.home-eyebrow {
  font-size: 9.5px;
  letter-spacing: 2px;
  font-weight: 600;
  color: color-mix(in srgb, var(--accent) 68%, var(--text-muted));
}

.home-heading h1 {
  margin-top: 8px;
  font-family: var(--font-display);
  font-size: 34px;
  line-height: 1.18;
  font-weight: 700;
  letter-spacing: -0.8px;
  color: var(--text-primary);
}

.home-heading p {
  max-width: 560px;
  margin: 8px auto 0;
  font-size: 12.5px;
  line-height: 1.8;
  color: var(--text-muted);
}

.status-chip {
  position: absolute;
  top: 18px;
  right: 0;
  display: inline-flex;
  align-items: center;
  gap: 7px;
  padding: 6px 10px;
  border: 1px solid color-mix(in srgb, var(--accent) 22%, transparent);
  border-radius: 8px;
  background: color-mix(in srgb, var(--bg-card-solid) 80%, transparent);
  color: var(--text-secondary);
  font-size: 10.5px;
  box-shadow: var(--shadow-2);
}

.status-chip-dot {
  width: 6px;
  height: 6px;
  border-radius: 999px;
  background: #d9a441;
  box-shadow: 0 0 0 3px rgba(217, 164, 65, 0.12);
}

.status-chip-dot.ready {
  background: #3fbf8a;
  box-shadow: 0 0 0 3px rgba(63, 191, 138, 0.12);
}

.home-alert {
  margin-bottom: 14px;
}

.home-layout {
  display: grid;
  grid-template-columns: minmax(0, 1.65fr) minmax(300px, 0.86fr);
  gap: 16px;
  align-items: start;
}

.home-main,
.home-side {
  display: flex;
  flex-direction: column;
  gap: 14px;
  min-width: 0;
}

.panel {
  padding: 20px 22px;
  border-radius: 14px;
}

.panel-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 14px;
}

.panel-head.compact {
  margin-bottom: 12px;
  align-items: center;
}

.panel-kicker {
  font-size: 9.5px;
  letter-spacing: 1.4px;
  font-weight: 600;
  color: var(--text-muted);
}

.panel h2 {
  margin-top: 3px;
  font-size: 19px;
  font-weight: 650;
  color: var(--text-primary);
  letter-spacing: -0.2px;
}

.fact-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 8px;
  margin-top: 14px;
}

.fact {
  padding: 10px 12px;
  border: 1px solid var(--border-subtle);
  border-radius: 9px;
  background: var(--bg-code);
}

.fact-label {
  display: block;
  font-size: 10px;
  color: var(--text-muted);
}

.fact-value {
  display: block;
  margin-top: 2px;
  font-size: 12.5px;
  font-weight: 600;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.path-line {
  display: flex;
  align-items: center;
  gap: 7px;
  margin-top: 10px;
  padding: 8px 10px;
  border-radius: 8px;
  background: var(--bg-code);
  color: var(--text-muted);
  font-size: 10.5px;
  overflow: hidden;
}

.path-line span {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.launch-row {
  display: flex;
  align-items: center;
  gap: 9px;
  margin-top: 16px;
}

.launch-button {
  min-width: 168px;
  height: 42px;
  border-radius: 9px;
  box-shadow: 0 10px 22px -14px color-mix(in srgb, var(--accent) 70%, transparent);
}

.launch-progress {
  margin-top: 14px;
}

.launch-progress-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 5px;
  font-size: 10.5px;
  color: var(--text-muted);
}

.launch-progress-track {
  height: 6px;
  border-radius: 999px;
  background: var(--bg-code);
  overflow: hidden;
}

.launch-progress-fill {
  height: 100%;
  border-radius: inherit;
  background: linear-gradient(
    90deg,
    var(--accent),
    color-mix(in srgb, var(--accent) 52%, #ffd4e8)
  );
  transition: width 0.3s ease;
}

.empty-inline {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 9px;
  padding: 26px 10px 8px;
  color: var(--text-muted);
  text-align: center;
}

.empty-inline p {
  max-width: 360px;
  font-size: 11.5px;
  line-height: 1.7;
}

.hint-line {
  margin-top: 10px;
  font-size: 11px;
  line-height: 1.7;
  color: var(--text-muted);
}

.text-link {
  border: 0;
  padding: 0;
  background: transparent;
  color: var(--accent);
  cursor: pointer;
  font-size: inherit;
}

.text-link:hover {
  text-decoration: underline;
}

.stats-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
}

.stat-card {
  padding: 0;
  border-radius: 12px;
  min-width: 0;
}

.stat-card :deep(.fluent-card-content) {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 14px;
}

.stat-icon {
  width: 32px;
  height: 32px;
  border-radius: 9px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: var(--rl-accent-soft);
  color: var(--accent);
  flex-shrink: 0;
}

.stat-copy {
  min-width: 0;
}

.stat-value {
  font-family: var(--font-num);
  font-size: 22px;
  line-height: 1.1;
  font-weight: 650;
  color: var(--text-primary);
}

.stat-label {
  margin-top: 2px;
  font-size: 11px;
  color: var(--text-secondary);
}

.recent-panel {
  padding-bottom: 14px;
}

.recent-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.recent-item {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  padding: 9px 8px;
  border: 0;
  border-radius: 8px;
  background: transparent;
  text-align: left;
  cursor: pointer;
  transition: background 0.15s ease;
}

.recent-item:hover {
  background: var(--bg-hover);
}

.recent-icon {
  width: 32px;
  height: 32px;
  border-radius: 9px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: var(--rl-accent-soft);
  color: var(--accent);
  flex-shrink: 0;
}

.recent-copy {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
}

.recent-copy strong {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.recent-copy small {
  margin-top: 1px;
  font-size: 10px;
  color: var(--text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.recent-time {
  font-size: 10px;
  color: var(--text-muted);
  flex-shrink: 0;
}

.recent-chevron {
  color: var(--text-muted);
  opacity: 0.65;
  flex-shrink: 0;
}

.recent-empty {
  padding: 18px 8px;
  font-size: 11px;
  color: var(--text-muted);
  text-align: center;
}

.dock-panel {
  padding: 20px;
}

.dock-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.dock-kicker {
  font-size: 9.5px;
  letter-spacing: 1.6px;
  font-weight: 600;
  color: var(--accent);
}

.dock-world {
  margin-top: 14px;
  padding: 12px 14px;
  border: 1px solid var(--border-subtle);
  border-radius: 10px;
  background: var(--bg-code);
}

.dock-world-name {
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.dock-world-meta {
  margin-top: 2px;
  font-size: 10.5px;
  color: var(--text-muted);
}

.dock-launch {
  width: 100%;
  height: 46px;
  margin-top: 12px;
  border-radius: 9px;
  justify-content: center;
  font-size: 13px;
  box-shadow: 0 12px 26px -14px color-mix(in srgb, var(--accent) 76%, transparent);
}

.dock-actions {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 6px;
  margin-top: 10px;
}

.dock-action {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 4px;
  padding: 8px 5px;
  border: 1px solid var(--border-subtle);
  border-radius: 8px;
  background: color-mix(in srgb, var(--bg-card-solid) 76%, transparent);
  color: var(--text-secondary);
  font-size: 9.5px;
  cursor: pointer;
  transition: background 0.15s ease, border-color 0.15s ease, color 0.15s ease;
}

.dock-action:hover {
  background: var(--bg-hover);
  border-color: var(--border-strong);
  color: var(--accent);
}

.dock-foot {
  margin-top: 12px;
  font-size: 10px;
  line-height: 1.65;
  color: var(--text-muted);
}

.profile-panel {
  padding: 20px;
}

.account-row {
  display: flex;
  align-items: center;
  gap: 11px;
  margin-bottom: 14px;
}

.account-avatar {
  width: 42px;
  height: 42px;
  border-radius: 13px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  font-family: var(--font-display);
  font-size: 19px;
  font-weight: 700;
  color: #fff;
  background: linear-gradient(145deg, var(--accent), color-mix(in srgb, var(--accent) 48%, #ffd4e8));
  box-shadow: 0 10px 22px -12px color-mix(in srgb, var(--accent) 72%, transparent);
}

.account-avatar img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  image-rendering: pixelated;
}

.account-copy {
  min-width: 0;
}

.account-name {
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
}

.account-note {
  margin-top: 2px;
  font-size: 10.5px;
  color: var(--text-muted);
}

.boundary-panel {
  padding: 0;
  background: color-mix(in srgb, var(--accent) 5%, var(--bg-card-solid));
  border-color: color-mix(in srgb, var(--accent) 16%, var(--border-subtle));
}

.boundary-panel :deep(.fluent-card-content) {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 18px;
}

.boundary-icon {
  width: 32px;
  height: 32px;
  border-radius: 9px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: var(--rl-accent-soft);
  color: var(--accent);
  flex-shrink: 0;
}

.boundary-panel h3 {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-primary);
}

.boundary-panel p {
  margin-top: 4px;
  font-size: 10.5px;
  line-height: 1.7;
  color: var(--text-muted);
}

@media (max-width: 1100px) {
  .home-header {
    padding-left: 0;
    padding-right: 0;
  }

  .status-chip {
    position: static;
    display: inline-flex;
    margin-top: 14px;
  }

  .home-layout {
    grid-template-columns: minmax(0, 1fr);
  }

  .stats-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 820px) {
  .winui-home {
    padding-left: 20px;
    padding-right: 20px;
  }

  .fact-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .stats-grid {
    grid-template-columns: minmax(0, 1fr);
  }

  .launch-row {
    flex-direction: column;
    align-items: stretch;
  }

  .launch-button {
    width: 100%;
  }

  .dock-actions {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
