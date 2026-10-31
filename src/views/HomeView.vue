<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import {
  FluentButton,
  FluentCard,
  FluentComboBox,
  FluentIcon,
  FluentInfoBar,
  FluentTextBox,
} from 'vue-fluent-widgets'
import { useAppStore } from '@/stores/app'
import { useSettingsStore } from '@/stores/settings'

const app = useAppStore()
const settings = useSettingsStore()
const router = useRouter()

const instanceItems = computed(() =>
  app.instances.map((item) => ({
    label: `${item.name}  ·  ${item.loader}`,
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
  if (app.launchState === 'running') return '再出发一次'
  if (app.launchState === 'error') return '再轻轻推一次'
  return '出发吧'
})

const launchDisabled = computed(
  () =>
    !app.activeInstance ||
    !settings.javaPath ||
    app.launchState === 'preparing' ||
    app.launchState === 'launching',
)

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

const activeInitial = computed(() => (settings.offlineUsername || 'R').slice(0, 1).toUpperCase())

function relativeTime(seconds: number): string {
  if (!seconds) return '还没有留下痕迹'
  const diff = Math.max(0, Date.now() / 1000 - seconds)
  if (diff < 60) return '刚刚'
  if (diff < 3600) return `${Math.floor(diff / 60)} 分钟前`
  if (diff < 86400) return `${Math.floor(diff / 3600)} 小时前`
  return `${Math.floor(diff / 86400)} 天前`
}

function launch(): void {
  void app.launchActive()
}
</script>

<template>
  <div class="page page-narrow home-page">
    <section class="hero rl-card">
      <div class="hero-ripples" aria-hidden="true">
        <span class="ring ring-1" />
        <span class="ring ring-2" />
        <span class="ring ring-3" />
        <span class="ring ring-4" />
        <span class="hero-spark spark-1" />
        <span class="hero-spark spark-2" />
      </div>

      <div class="hero-copy">
        <div class="hero-eyebrow">
          <span class="eyebrow-dot" />
          只守着你自己的世界 · 不替你带来任何游戏内容
        </div>
        <h1>让每一次启程，<br /><span>都留下自己的涟漪。</span></h1>
        <p>
          涟漪启动器只照顾你电脑里的世界。人家会替你把本地世界、模组和 Java
          一一理好，然后……把推开那扇门的主动权，交还给你。
        </p>

        <div class="launch-row">
          <FluentComboBox
            v-model="selectedId"
            :items="instanceItems"
            placeholder="想从哪个世界出发呢？"
            class="instance-picker"
          />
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
        </div>

        <div v-if="!app.instances.length" class="hero-hint">
          还没有发现世界呢……去
          <button class="text-link" type="button" @click="router.push('/instances')">世界页</button>
          找找看，或者把一个已经安好的 <span class="rl-mono">.minecraft</span> 轻轻放进来，好吗？
        </div>
        <div v-else-if="!settings.javaPath" class="hero-hint">
          还没有找到能开门的 Java 呀……去
          <button class="text-link" type="button" @click="router.push('/settings')">习惯页</button>
          挑一个本机的 Java，人家再陪你出发。
        </div>
      </div>

      <div class="hero-mark" aria-hidden="true">
        <div class="mark-orbit orbit-a" />
        <div class="mark-orbit orbit-b" />
        <div class="mark-orbit orbit-c" />
        <div class="mark-core">
          <span class="mark-letter">RL</span>
          <span class="mark-caption">RIPPLES</span>
        </div>
      </div>
    </section>

    <FluentInfoBar
      v-if="app.lastError"
      severity="error"
      title="有一圈涟漪没有接稳……"
      :message="app.lastError"
      :closable="false"
      class="home-alert"
    />

    <div class="rl-grid four stats-grid">
      <FluentCard v-for="item in stats" :key="item.label" class="stat-card" hoverable>
        <div class="stat-icon">
          <FluentIcon :icon="item.icon" :width="20" />
        </div>
        <div class="stat-copy">
          <div class="stat-value">{{ item.value }}</div>
          <div class="stat-label">{{ item.label }}</div>
          <div class="stat-hint">{{ item.hint }}</div>
        </div>
      </FluentCard>
    </div>

    <div class="rl-grid two lower-grid">
      <FluentCard class="panel active-panel">
        <div class="panel-head">
          <div>
            <div class="panel-kicker">此刻的世界</div>
            <h2>{{ app.activeInstance?.name ?? '还没有选好要去的世界' }}</h2>
          </div>
          <FluentButton
            variant="subtle"
            size="sm"
            @click="router.push('/instances')"
          >
            整理世界
            <FluentIcon icon="arrow-right-16-regular" :width="15" />
          </FluentButton>
        </div>

        <template v-if="app.activeInstance">
          <div class="instance-facts">
            <div class="fact">
              <span class="fact-label">版本</span>
              <span class="fact-value">{{ app.activeInstance.version }}</span>
            </div>
            <div class="fact">
              <span class="fact-label">加载器</span>
              <span class="fact-value">{{ app.activeInstance.loader }}</span>
            </div>
            <div class="fact">
              <span class="fact-label">模组</span>
              <span class="fact-value">{{ app.activeInstance.modCount }}</span>
            </div>
            <div class="fact">
              <span class="fact-label">上次有人来过</span>
              <span class="fact-value">{{ relativeTime(app.activeInstance.lastModified) }}</span>
            </div>
          </div>
          <div class="path-line">
            <FluentIcon icon="folder-20-regular" :width="15" />
            <span class="rl-mono">{{ app.activeInstance.gameDir }}</span>
          </div>
          <div class="quick-actions">
            <button class="quick-action" type="button" @click="router.push(`/instances/${app.activeInstance.id}`)">
              <FluentIcon icon="apps-list-20-regular" :width="17" />
              翻开这一页
            </button>
            <button class="quick-action" type="button" @click="router.push('/logs')">
              <FluentIcon icon="document-text-20-regular" :width="17" />
              听听它说了什么
            </button>
            <button class="quick-action" type="button" @click="app.refreshInstances()">
              <FluentIcon icon="arrow-clockwise-20-regular" :width="17" />
              再找一遍
            </button>
          </div>
        </template>
        <div v-else class="panel-empty">
          <FluentIcon icon="layer-20-regular" :width="30" />
          <p>人家去本地目录里找找看……或者，你把一个已经安好的世界轻轻放进来，好吗？</p>
          <FluentButton variant="secondary" @click="router.push('/instances')">去看看世界</FluentButton>
        </div>
      </FluentCard>

      <FluentCard class="panel account-panel">
        <div class="panel-head">
          <div>
            <div class="panel-kicker">只属于你的名字</div>
            <h2>本地名字</h2>
          </div>
          <span class="rl-chip">只留在这里</span>
        </div>

        <div class="account-row">
          <div class="account-avatar">{{ activeInitial }}</div>
          <div class="account-copy">
            <div class="account-name">{{ settings.offlineUsername || 'Ripple' }}</div>
            <div class="account-note">只是用来在离线时呼唤你，不会飘到任何服务器上</div>
          </div>
        </div>

        <FluentTextBox
          v-model="settings.offlineUsername"
          label="离线时，你想被怎样称呼？"
          placeholder="给自己取一个名字"
          description="正版登录会在以后以一个可选的小插件出现。现在，先让人家记住这个名字，好吗？"
        />

        <div class="account-footer">
          <div class="account-chip">
            <FluentIcon icon="shield-checkmark-20-regular" :width="16" />
            留在本地
          </div>
          <div class="account-chip">
            <FluentIcon icon="cloud-off-20-regular" :width="16" />
            不替你找内容
          </div>
        </div>
      </FluentCard>
    </div>

    <FluentInfoBar
      severity="info"
      title="涟漪的边界"
      message="人家不会替你带来游戏本体、模组、材质、光影、数据包或整合包……这些都要你自己准备好。涟漪只负责认路、整理和出发，也只更新它自己。这样，故事才干干净净地留在你手里。"
      :closable="false"
      class="home-notice"
    />
  </div>
</template>

<style scoped>
.home-page {
  padding-top: 22px;
}

.hero {
  position: relative;
  min-height: 300px;
  display: flex;
  align-items: stretch;
  gap: 24px;
  padding: 38px 40px;
  overflow: hidden;
  border-radius: 22px;
  background:
    radial-gradient(circle at 82% 18%, color-mix(in srgb, var(--accent) 22%, transparent), transparent 34%),
    radial-gradient(circle at 14% 100%, rgba(242, 167, 195, 0.16), transparent 36%),
    linear-gradient(135deg, color-mix(in srgb, var(--bg-card-solid) 92%, var(--accent) 8%), color-mix(in srgb, var(--bg-card-solid) 82%, transparent));
  border: 1px solid color-mix(in srgb, var(--accent) 18%, var(--border-strong));
  box-shadow: var(--rl-glow);
}

.hero-copy {
  position: relative;
  z-index: 2;
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  justify-content: center;
}

.hero-eyebrow {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  align-self: flex-start;
  padding: 5px 10px;
  border-radius: 999px;
  border: 1px solid color-mix(in srgb, var(--accent) 28%, transparent);
  background: color-mix(in srgb, var(--accent) 9%, transparent);
  color: color-mix(in srgb, var(--accent) 78%, var(--text-primary));
  font-size: 11px;
  letter-spacing: 0.4px;
}

.eyebrow-dot {
  width: 6px;
  height: 6px;
  border-radius: 999px;
  background: var(--accent);
  box-shadow: 0 0 8px var(--accent);
}

.hero h1 {
  margin-top: 18px;
  font-family: var(--font-display);
  font-size: clamp(30px, 4vw, 46px);
  line-height: 1.16;
  letter-spacing: -1.2px;
  font-weight: 650;
  color: var(--text-primary);
}

.hero h1 span {
  color: var(--accent);
}

.hero p {
  max-width: 580px;
  margin-top: 14px;
  color: var(--text-secondary);
  font-size: 13.5px;
  line-height: 1.8;
}

.launch-row {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 24px;
  max-width: 680px;
}

.instance-picker {
  flex: 1;
  min-width: 0;
}

.launch-button {
  flex-shrink: 0;
  min-width: 148px;
  box-shadow: 0 10px 24px -12px color-mix(in srgb, var(--accent) 80%, transparent);
}

.hero-hint {
  margin-top: 12px;
  font-size: 12px;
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

.hero-mark {
  position: relative;
  flex: 0 0 230px;
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1;
}

.mark-orbit {
  position: absolute;
  border: 1px solid color-mix(in srgb, var(--accent) 34%, transparent);
  border-radius: 999px;
  animation: orbit-breathe 6s ease-in-out infinite;
}

.orbit-a {
  width: 150px;
  height: 150px;
  opacity: 0.9;
}

.orbit-b {
  width: 196px;
  height: 196px;
  opacity: 0.45;
  animation-delay: -1.6s;
}

.orbit-c {
  width: 236px;
  height: 236px;
  opacity: 0.2;
  animation-delay: -3.2s;
}

.mark-core {
  width: 106px;
  height: 106px;
  border-radius: 32px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 2px;
  background:
    radial-gradient(circle at 30% 20%, rgba(255, 255, 255, 0.3), transparent 40%),
    linear-gradient(145deg, color-mix(in srgb, var(--accent) 88%, #fff 12%), color-mix(in srgb, var(--accent) 58%, #0d1324 42%));
  box-shadow:
    0 24px 60px -24px color-mix(in srgb, var(--accent) 72%, transparent),
    inset 0 1px 0 rgba(255, 255, 255, 0.35);
  color: #fff;
  transform: rotate(-6deg);
}

.mark-letter {
  font-family: var(--font-display);
  font-size: 30px;
  font-weight: 700;
  letter-spacing: -1px;
}

.mark-caption {
  font-size: 8px;
  letter-spacing: 2.6px;
  opacity: 0.78;
}

.hero-ripples {
  position: absolute;
  inset: 0;
  pointer-events: none;
}

.ring {
  position: absolute;
  border-radius: 999px;
  border: 1px solid color-mix(in srgb, var(--accent) 20%, transparent);
}

.ring-1 {
  width: 380px;
  height: 380px;
  right: -110px;
  top: -140px;
}

.ring-2 {
  width: 520px;
  height: 520px;
  right: -180px;
  top: -210px;
  opacity: 0.55;
}

.ring-3 {
  width: 660px;
  height: 660px;
  right: -250px;
  top: -280px;
  opacity: 0.3;
}

.ring-4 {
  width: 800px;
  height: 800px;
  right: -320px;
  top: -350px;
  opacity: 0.16;
}

.hero-spark {
  position: absolute;
  width: 5px;
  height: 5px;
  border-radius: 999px;
  background: var(--rl-pink);
  box-shadow: 0 0 12px var(--rl-pink);
  opacity: 0.8;
}

.spark-1 {
  left: 58%;
  top: 24%;
}

.spark-2 {
  left: 47%;
  bottom: 18%;
  width: 3px;
  height: 3px;
  background: var(--rl-cyan);
  box-shadow: 0 0 10px var(--rl-cyan);
}

.stats-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  margin-top: 16px;
}

.stat-card {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  padding: 16px;
  min-width: 0;
}

.stat-icon {
  width: 36px;
  height: 36px;
  border-radius: 10px;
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
  font-size: 24px;
  line-height: 1.1;
  font-weight: 650;
  color: var(--text-primary);
}

.stat-label {
  margin-top: 3px;
  font-size: 12px;
  color: var(--text-secondary);
}

.stat-hint {
  margin-top: 2px;
  font-size: 10.5px;
  color: var(--text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.lower-grid {
  margin-top: 16px;
}

.panel {
  padding: 20px;
}

.panel-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 16px;
}

.panel-kicker {
  font-size: 9.5px;
  letter-spacing: 1.6px;
  color: var(--text-muted);
  font-weight: 600;
}

.panel h2 {
  margin-top: 3px;
  font-size: 17px;
  font-weight: 600;
  color: var(--text-primary);
}

.instance-facts {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
}

.fact {
  padding: 10px 12px;
  border-radius: 10px;
  background: color-mix(in srgb, var(--bg-code) 60%, transparent);
  border: 1px solid var(--border-subtle);
}

.fact-label {
  display: block;
  font-size: 10.5px;
  color: var(--text-muted);
}

.fact-value {
  display: block;
  margin-top: 2px;
  font-size: 13px;
  font-weight: 600;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.path-line {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 12px;
  padding: 9px 11px;
  border-radius: 8px;
  background: var(--bg-code);
  color: var(--text-muted);
  font-size: 11px;
  overflow: hidden;
}

.path-line span {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.quick-actions {
  display: flex;
  gap: 8px;
  margin-top: 14px;
  flex-wrap: wrap;
}

.quick-action {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 7px 10px;
  border-radius: 8px;
  border: 1px solid var(--border-subtle);
  background: transparent;
  color: var(--text-secondary);
  font-size: 11.5px;
  cursor: pointer;
  transition: background 0.15s ease, border-color 0.15s ease;
}

.quick-action:hover {
  background: var(--bg-hover);
  border-color: var(--border-strong);
}

.panel-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  padding: 26px 10px;
  color: var(--text-muted);
  text-align: center;
}

.panel-empty p {
  max-width: 320px;
  font-size: 12px;
  line-height: 1.7;
}

.account-row {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 16px;
}

.account-avatar {
  width: 46px;
  height: 46px;
  border-radius: 14px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-family: var(--font-display);
  font-size: 21px;
  font-weight: 700;
  color: #fff;
  background: linear-gradient(145deg, var(--accent), color-mix(in srgb, var(--rl-pink) 70%, var(--accent)));
  box-shadow: 0 10px 24px -12px color-mix(in srgb, var(--accent) 80%, transparent);
}

.account-copy {
  min-width: 0;
}

.account-name {
  font-size: 15px;
  font-weight: 600;
  color: var(--text-primary);
}

.account-note {
  margin-top: 2px;
  font-size: 11px;
  color: var(--text-muted);
}

.account-footer {
  display: flex;
  gap: 8px;
  margin-top: 16px;
  flex-wrap: wrap;
}

.account-chip {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 5px 8px;
  border-radius: 7px;
  background: var(--bg-code);
  color: var(--text-muted);
  font-size: 10.5px;
}

.home-alert,
.home-notice {
  margin-top: 14px;
}

@keyframes orbit-breathe {
  0%, 100% { transform: scale(1); opacity: 0.55; }
  50% { transform: scale(1.04); opacity: 0.9; }
}

@media (max-width: 1180px) {
  .hero-mark {
    flex-basis: 180px;
  }

  .stats-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 900px) {
  .hero {
    padding: 28px 22px;
  }

  .hero-mark {
    display: none;
  }

  .launch-row {
    flex-direction: column;
    align-items: stretch;
  }

  .instance-facts {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
