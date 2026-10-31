<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { gsap } from 'gsap'
import { FluentButton, FluentIcon, FluentInfoBar } from 'vue-fluent-widgets'
import cyreneArt from '@/assets/brand/cyrene-full.png'
import { bridge } from '@/lib/bridge'
import { useAccountStore } from '@/stores/account'
import { useAppStore } from '@/stores/app'
import { useSettingsStore } from '@/stores/settings'

const app = useAppStore()
const account = useAccountStore()
const settings = useSettingsStore()
const router = useRouter()

const active = computed(() => app.activeInstance)

const microsoftProfile = computed(() =>
  settings.accountMode === 'microsoft' ? account.state.account : null,
)
const currentProfile = computed(() => settings.activeProfile)
const microsoftConnected = computed(
  () => settings.accountMode === 'microsoft' && account.state.connected,
)
const displayName = computed(() => {
  if (currentProfile.value) return currentProfile.value.name
  if (microsoftProfile.value) return microsoftProfile.value.name
  return settings.offlineUsername || 'Ripple'
})
const accountNote = computed(() => {
  if (currentProfile.value?.kind === 'offline') return '当前为离线模式'
  if (currentProfile.value?.kind === 'authlib') return '第三方认证 · 本地档案'
  if (settings.accountMode === 'microsoft') {
    return microsoftConnected.value ? '微软正版 · 已登录' : '去账号页把门推开'
  }
  return '离线档案 · 只在这台电脑上'
})
const accountInitial = computed(() =>
  (currentProfile.value?.name || microsoftProfile.value?.name || settings.offlineUsername || 'R')
    .slice(0, 1)
    .toUpperCase(),
)
const skinUrl = computed(
  () => currentProfile.value?.skinUrl || microsoftProfile.value?.skinUrl || '',
)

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

const artStyle = computed(() => ({
  backgroundImage: `url(${cyreneArt})`,
}))

interface WorldGeometry {
  top: number
  height: number
  center: number
  bottom: number
}

const WORLD_INDICATOR_HEIGHT = 22
const worldListRef = ref<HTMLElement | null>(null)
const worldIndicatorRef = ref<HTMLElement | null>(null)
const worldItemRefs = ref<HTMLElement[]>([])
let previousWorldGeometry: WorldGeometry | null = null
let worldResizeObserver: ResizeObserver | null = null
let worldFrame: number | null = null
let worldAnimate = false

function setWorldRef(element: Element | null, index: number): void {
  if (element instanceof HTMLElement) worldItemRefs.value[index] = element
}

function measureWorld(element: HTMLElement): WorldGeometry | null {
  const list = worldListRef.value
  if (!list) return null
  const listRect = list.getBoundingClientRect()
  const rect = element.getBoundingClientRect()
  const center =
    rect.top - listRect.top + list.scrollTop + rect.height / 2
  const top = center - WORLD_INDICATOR_HEIGHT / 2
  return {
    top,
    height: WORLD_INDICATOR_HEIGHT,
    center,
    bottom: top + WORLD_INDICATOR_HEIGHT,
  }
}

function applyWorld(indicator: HTMLElement, geometry: WorldGeometry): void {
  gsap.set(indicator, { top: geometry.top, height: geometry.height, opacity: 1 })
}

function syncWorldIndicator(animate: boolean): void {
  const indicator = worldIndicatorRef.value
  if (!indicator) return
  const index = app.instances.findIndex((item) => item.id === app.activeInstanceId)
  const element = worldItemRefs.value[index]
  if (!element) {
    gsap.to(indicator, { opacity: 0, duration: 0.14, ease: 'power2.out' })
    previousWorldGeometry = null
    return
  }

  const next = measureWorld(element)
  if (!next) return
  gsap.killTweensOf(indicator)

  if (!previousWorldGeometry || !animate) {
    applyWorld(indicator, next)
    previousWorldGeometry = next
    return
  }

  if (Math.abs(previousWorldGeometry.center - next.center) < 0.5) {
    applyWorld(indicator, next)
    previousWorldGeometry = next
    return
  }

  const direction = next.center > previousWorldGeometry.center ? 'down' : 'up'
  const stretchTop = direction === 'down' ? previousWorldGeometry.top : next.top
  const stretchBottom =
    direction === 'down' ? next.bottom : previousWorldGeometry.bottom

  gsap.set(indicator, {
    top: previousWorldGeometry.top,
    height: previousWorldGeometry.height,
    opacity: 1,
  })
  gsap
    .timeline({ defaults: { overwrite: 'auto' } })
    .to(indicator, {
      top: stretchTop,
      height: Math.max(WORLD_INDICATOR_HEIGHT, stretchBottom - stretchTop),
      duration: 0.14,
      ease: 'power2.out',
    })
    .to(indicator, {
      top: next.top,
      height: next.height,
      duration: 0.17,
      ease: 'power3.inOut',
    })

  previousWorldGeometry = next
}

function scheduleWorldIndicator(animate: boolean): void {
  worldAnimate = worldAnimate || animate
  void nextTick(() => {
    if (worldFrame !== null) return
    worldFrame = window.requestAnimationFrame(() => {
      const shouldAnimate = worldAnimate
      worldAnimate = false
      worldFrame = null
      syncWorldIndicator(shouldAnimate)
    })
  })
}

watch(() => app.activeInstanceId, () => scheduleWorldIndicator(true))

onMounted(() => {
  scheduleWorldIndicator(false)
  worldResizeObserver = new ResizeObserver(() => scheduleWorldIndicator(false))
  if (worldListRef.value) {
    worldResizeObserver.observe(worldListRef.value)
    worldListRef.value.addEventListener('scroll', () => scheduleWorldIndicator(false))
  }
  void document.fonts?.ready.then(() => scheduleWorldIndicator(false))
})

onBeforeUnmount(() => {
  if (worldFrame !== null) window.cancelAnimationFrame(worldFrame)
  worldResizeObserver?.disconnect()
  if (worldIndicatorRef.value) gsap.killTweensOf(worldIndicatorRef.value)
})

function selectInstance(id: string): void {
  app.setActiveInstance(id)
}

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

function openSetup(): void {
  if (active.value) {
    void router.push({
      name: 'instance-detail',
      params: { id: active.value.id },
      query: { tab: 'setup' },
    })
  }
}

function revealActive(): void {
  if (active.value) {
    void bridge.revealPath(active.value.contentDir || active.value.gameDir)
  }
}

onMounted(() => {
  void account.refresh()
})
</script>

<template>
  <div class="launch-page">
    <aside class="world-column">
      <div class="world-head">
        <div>
          <div class="world-kicker">WORLDS</div>
          <h2>你的世界</h2>
        </div>
        <button type="button" class="world-manage" @click="openInstances">整理</button>
      </div>

      <div ref="worldListRef" class="world-list">
        <span ref="worldIndicatorRef" class="world-indicator" aria-hidden="true" />
        <button
          v-for="(instance, index) in app.instances"
          :key="instance.id"
          :ref="(element) => setWorldRef(element as Element | null, index)"
          type="button"
          class="world-item"
          :class="{ active: instance.id === app.activeInstanceId }"
          @click="selectInstance(instance.id)"
        >
          <span class="world-icon">
            <FluentIcon icon="layer-20-regular" :width="18" />
          </span>
          <span class="world-copy">
            <strong>{{ instance.name }}</strong>
            <span>{{ instance.version }} · {{ instance.loader }} · {{ instance.modCount }} Mod</span>
          </span>
        </button>

        <div v-if="!app.instances.length" class="world-empty">
          <FluentIcon icon="apps-list-20-regular" :width="22" />
          <span>还没有找到本地世界</span>
          <button type="button" @click="openInstances">去添加一个</button>
        </div>
      </div>

      <button type="button" class="world-add" @click="openInstances">
        <FluentIcon icon="add-20-regular" :width="15" />
        添加 / 导入世界
      </button>

      <button type="button" class="account-mini" @click="openAccount">
        <span class="account-avatar">
          <img v-if="skinUrl" :src="skinUrl" alt="" />
          <span v-else>{{ accountInitial }}</span>
        </span>
        <span class="account-copy">
          <strong>{{ displayName }}</strong>
          <span>{{ accountNote }}</span>
        </span>
        <FluentIcon icon="chevron-right-20-regular" :width="14" />
      </button>
    </aside>

    <main class="launch-stage">
      <div class="stage-art" :style="artStyle" aria-hidden="true" />
      <div class="stage-glow" aria-hidden="true" />

      <Transition name="world-swap" mode="out-in">
        <div :key="app.activeInstanceId || 'empty'" class="stage-content">
      <template v-if="active">
        <div class="stage-top">
          <span class="stage-kicker">RIPPLES LAUNCHER · 现在出发</span>
          <span class="stage-state" :class="{ live: app.launchState === 'running' }">
            <span class="state-dot" />
            {{ app.launchState === 'running' ? '故事正在发生' : '准备好啦' }}
          </span>
        </div>

        <h1>{{ active.name }}</h1>
        <p class="stage-sub">
          Minecraft {{ active.version }} · {{ active.loader }} · Java {{ active.javaVersion }}+
        </p>

        <div class="stage-stats">
          <div class="stat">
            <strong>{{ active.modCount }}</strong>
            <span>模组</span>
          </div>
          <div class="stat">
            <strong>{{ active.resourcePackCount }}</strong>
            <span>资源包</span>
          </div>
          <div class="stat">
            <strong>{{ active.shaderPackCount }}</strong>
            <span>光影</span>
          </div>
          <div class="stat">
            <strong>{{ active.saveCount }}</strong>
            <span>存档</span>
          </div>
        </div>

        <div class="stage-actions">
          <FluentButton
            v-if="['preparing', 'launching', 'running'].includes(app.launchState)"
            variant="secondary"
            class="launch-main"
            @click="cancel"
          >
            <FluentIcon icon="stop-20-regular" :width="17" />
            先停下
          </FluentButton>
          <FluentButton
            v-else
            variant="primary"
            class="launch-main"
            :disabled="launchDisabled"
            @click="launch"
          >
            <FluentIcon icon="play-20-regular" :width="17" />
            {{ launchLabel }}
          </FluentButton>
          <FluentButton variant="secondary" @click="openSetup">
            <FluentIcon icon="settings-20-regular" :width="16" />
            版本设置
          </FluentButton>
          <FluentButton variant="subtle" @click="openCurrent">
            <FluentIcon icon="info-20-regular" :width="16" />
            世界详情
          </FluentButton>
        </div>

        <div class="stage-links">
          <button type="button" @click="revealActive">打开目录</button>
          <span>·</span>
          <button type="button" @click="openLogs">看看心跳</button>
          <span>·</span>
          <button type="button" @click="openInstances">整理世界</button>
        </div>

        <div class="stage-foot">
          <span>
            <FluentIcon icon="code-20-regular" :width="14" />
            {{ app.javaSummary }}
          </span>
          <span>{{ app.instances.length }} 个本地世界</span>
        </div>
      </template>

      <template v-else>
        <div class="stage-empty">
          <span class="stage-kicker">RIPPLES LAUNCHER</span>
          <h1>先把一个世界<br />轻轻放进来吧。</h1>
          <p>人家只读你电脑里的世界。去「世界」页添加已有文件夹，或者导入一个整合包。</p>
          <FluentButton variant="primary" @click="openInstances">
            <FluentIcon icon="folder-add-20-regular" :width="16" />
            去添加世界
          </FluentButton>
        </div>
      </template>
        </div>
      </Transition>

      <FluentInfoBar
        v-if="app.lastError"
        severity="error"
        title="这一步没有站稳……"
        :message="app.lastError"
        :closable="false"
        class="stage-error"
      />
    </main>
  </div>
</template>

<style scoped>
.launch-page {
  height: 100%;
  min-height: 0;
  display: grid;
  grid-template-columns: 300px minmax(0, 1fr);
  gap: 20px;
  padding: 24px 28px;
  overflow-y: auto;
  overflow-x: hidden;
}

.world-column {
  display: flex;
  flex-direction: column;
  min-height: 0;
  padding: 18px;
  border: 1px solid var(--border-subtle);
  border-radius: 18px;
  background: color-mix(in srgb, var(--bg-card-solid) 76%, transparent);
  box-shadow: var(--shadow-8);
}

.world-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 10px;
}

.world-kicker {
  color: var(--accent);
  font-size: 9px;
  font-weight: 650;
  letter-spacing: 0.14em;
}

.world-head h2 {
  margin: 3px 0 0;
  color: var(--text-primary);
  font-size: 18px;
}

.world-manage {
  padding: 3px 7px;
  border: 0;
  border-radius: 7px;
  background: transparent;
  color: var(--text-muted);
  font-size: 10px;
  cursor: pointer;
}

.world-manage:hover {
  background: var(--bg-hover);
  color: var(--accent);
}

.world-list {
  position: relative;
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
  overflow-y: auto;
  padding-right: 2px;
}

.world-indicator {
  position: absolute;
  left: 0;
  top: 0;
  width: 3px;
  height: 22px;
  border-radius: 2px;
  background: var(--accent);
  opacity: 0;
  pointer-events: none;
}

.world-item {
  position: relative;
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  padding: 9px 10px;
  border: 0;
  border-radius: 10px;
  background: transparent;
  text-align: left;
  cursor: pointer;
}

.world-item:hover {
  background: var(--bg-hover);
}

.world-item.active {
  background: transparent;
}

.world-item.active .world-copy strong {
  color: var(--accent);
}

.world-icon {
  width: 34px;
  height: 34px;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 9px;
  background: var(--rl-accent-soft);
  color: var(--accent);
}

.world-copy {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.world-copy strong {
  color: var(--text-primary);
  font-size: 12px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.world-copy span {
  color: var(--text-muted);
  font-size: 9.5px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.world-item.active .world-copy strong {
  color: var(--accent);
}

.world-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 26px 12px;
  color: var(--text-muted);
  font-size: 10.5px;
  text-align: center;
}

.world-empty button {
  border: 0;
  background: transparent;
  color: var(--accent);
  font-size: 10.5px;
  cursor: pointer;
}

.world-add {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  width: 100%;
  height: 34px;
  margin-top: 9px;
  border: 1px dashed var(--border-strong);
  border-radius: 9px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 10.5px;
  cursor: pointer;
}

.world-add:hover {
  border-color: var(--accent);
  color: var(--accent);
}

.account-mini {
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  margin-top: 10px;
  padding: 9px 2px 0;
  border: 0;
  border-top: 1px solid var(--border-subtle);
  background: transparent;
  text-align: left;
  cursor: pointer;
}

.account-avatar {
  width: 30px;
  height: 30px;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border-radius: 9px;
  background: linear-gradient(145deg, var(--accent), color-mix(in srgb, var(--accent) 42%, #ffd4e8));
  color: #fff;
  font-size: 12px;
  font-weight: 700;
}

.account-avatar img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  image-rendering: pixelated;
}

.account-copy {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.account-copy strong {
  color: var(--text-primary);
  font-size: 11.5px;
}

.account-copy span {
  color: var(--text-muted);
  font-size: 9px;
}

.launch-stage {
  position: relative;
  display: flex;
  flex-direction: column;
  min-width: 0;
  padding: 30px 34px;
  border: 1px solid var(--border-subtle);
  border-radius: 22px;
  background:
    radial-gradient(circle at 78% 18%, color-mix(in srgb, var(--accent) 10%, transparent), transparent 40%),
    linear-gradient(145deg, color-mix(in srgb, var(--bg-card-solid) 96%, #fff), color-mix(in srgb, var(--bg-card-solid) 72%, #ffeaf4));
  box-shadow: var(--shadow-8);
  overflow: hidden;
}

.stage-art {
  position: absolute;
  right: 26px;
  bottom: 26px;
  width: 200px;
  height: 200px;
  background-size: contain;
  background-repeat: no-repeat;
  background-position: center;
  opacity: 0.18;
  pointer-events: none;
}

.stage-glow {
  position: absolute;
  left: 40%;
  top: -160px;
  width: 420px;
  height: 420px;
  border-radius: 50%;
  background: color-mix(in srgb, var(--accent) 10%, transparent);
  filter: blur(80px);
  pointer-events: none;
}

.stage-top {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
}

.stage-content {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
}

.world-swap-enter-active,
.world-swap-leave-active {
  transition:
    opacity 0.2s ease,
    transform 0.24s cubic-bezier(0.22, 1, 0.36, 1);
}

.world-swap-enter-from {
  opacity: 0;
  transform: translateX(10px);
}

.world-swap-leave-to {
  opacity: 0;
  transform: translateX(-8px);
}

.stage-kicker {
  color: var(--accent);
  font-size: 10px;
  font-weight: 650;
  letter-spacing: 0.16em;
}

.stage-state {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  color: var(--text-muted);
  font-size: 9.5px;
}

.state-dot {
  width: 6px;
  height: 6px;
  border-radius: 999px;
  background: var(--text-muted);
}

.stage-state.live .state-dot {
  background: #3fbf8a;
  box-shadow: 0 0 0 3px rgba(63, 191, 138, 0.14);
}

.launch-stage h1 {
  position: relative;
  z-index: 1;
  margin: 22px 0 6px;
  color: var(--text-primary);
  font-size: clamp(34px, 4.4vw, 62px);
  line-height: 1.08;
  letter-spacing: -0.04em;
}

.stage-sub {
  position: relative;
  z-index: 1;
  margin: 0;
  color: var(--text-secondary);
  font-size: 12px;
}

.stage-stats {
  position: relative;
  z-index: 1;
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 8px;
  max-width: 520px;
  margin-top: 26px;
}

.stat {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 11px 13px;
  border: 1px solid var(--border-subtle);
  border-radius: 11px;
  background: color-mix(in srgb, var(--bg-card-solid) 56%, transparent);
}

.stat strong {
  color: var(--text-primary);
  font-size: 19px;
}

.stat span {
  color: var(--text-muted);
  font-size: 9.5px;
}

.stage-actions {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
  margin-top: 28px;
}

.launch-main {
  min-width: 168px;
  height: 42px;
  font-size: 13px;
}

.stage-links {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  gap: 7px;
  margin-top: 14px;
  color: var(--text-muted);
  font-size: 9.5px;
}

.stage-links button {
  border: 0;
  background: transparent;
  color: var(--text-muted);
  font-size: 9.5px;
  cursor: pointer;
}

.stage-links button:hover {
  color: var(--accent);
}

.stage-foot {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-top: auto;
  padding-top: 20px;
  color: var(--text-muted);
  font-size: 9.5px;
}

.stage-foot span {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.stage-empty {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 10px;
  margin: auto 0;
}

.stage-empty h1 {
  margin: 0;
}

.stage-empty p {
  max-width: 420px;
  margin: 0 0 8px;
  color: var(--text-muted);
  font-size: 11.5px;
  line-height: 1.7;
}

.stage-error {
  position: relative;
  z-index: 1;
  margin-top: 16px;
}

@media (max-width: 1060px) {
  .launch-page {
    grid-template-columns: 250px minmax(0, 1fr);
    gap: 14px;
    padding: 18px;
  }

  .launch-stage {
    padding: 24px;
  }

  .stage-stats {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 820px) {
  .launch-page {
    grid-template-columns: minmax(0, 1fr);
    overflow-y: auto;
  }

  .world-column {
    max-height: 220px;
  }

  .world-list {
    overflow-y: auto;
  }

  .launch-stage {
    min-height: 460px;
  }

  .stage-art {
    width: 140px;
    height: 140px;
    opacity: 0.14;
  }
}
</style>
