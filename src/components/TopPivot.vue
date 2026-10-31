<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { gsap } from 'gsap'
import { useRoute, useRouter } from 'vue-router'
import { FluentIcon } from 'vue-fluent-widgets'
import { useAccountStore } from '@/stores/account'
import { useDownloadStore } from '@/stores/download'
import { useTasksStore } from '@/stores/tasks'

const route = useRoute()
const router = useRouter()
const tasks = useTasksStore()
const account = useAccountStore()
const downloads = useDownloadStore()

const items = [
  { id: 'launch', label: '启动', icon: 'play-20-regular', to: '/' },
  { id: 'download', label: '下载', icon: 'arrow-download-20-regular', to: '/download' },
  { id: 'settings', label: '设置', icon: 'settings-20-regular', to: '/settings' },
  { id: 'more', label: '更多', icon: 'apps-20-regular', to: '/more' },
]

const active = computed(() => {
  const meta = String(route.meta.top || '')
  if (meta) return meta
  if (route.path.startsWith('/download')) return 'download'
  if (route.path.startsWith('/settings')) return 'settings'
  if (route.path.startsWith('/more') || route.path.startsWith('/about')) return 'more'
  return 'launch'
})

interface HorizontalGeometry {
  left: number
  width: number
  center: number
  right: number
}

const INSET = 10
const pivotLinksRef = ref<HTMLElement | null>(null)
const indicatorRef = ref<HTMLElement | null>(null)
const linkRefs = ref<HTMLElement[]>([])
let previousGeometry: HorizontalGeometry | null = null
let resizeObserver: ResizeObserver | null = null
let syncFrame: number | null = null
let syncAnimate = false

function setLinkRef(element: Element | null, index: number): void {
  if (element instanceof HTMLElement) linkRefs.value[index] = element
}

function measure(element: HTMLElement): HorizontalGeometry | null {
  const parent = pivotLinksRef.value
  if (!parent) return null
  const parentRect = parent.getBoundingClientRect()
  const rect = element.getBoundingClientRect()
  const left = rect.left - parentRect.left + INSET
  const width = Math.max(0, rect.width - INSET * 2)
  return { left, width, center: left + width / 2, right: left + width }
}

function apply(indicator: HTMLElement, geometry: HorizontalGeometry): void {
  gsap.set(indicator, { left: geometry.left, width: geometry.width, opacity: 1 })
}

function syncIndicator(animate: boolean): void {
  const indicator = indicatorRef.value
  if (!indicator) return
  const index = items.findIndex((item) => item.id === active.value)
  const element = linkRefs.value[index]
  if (!element) {
    gsap.to(indicator, { opacity: 0, duration: 0.14, ease: 'power2.out' })
    previousGeometry = null
    return
  }

  const next = measure(element)
  if (!next) return
  gsap.killTweensOf(indicator)

  if (!previousGeometry || !animate) {
    apply(indicator, next)
    previousGeometry = next
    return
  }

  if (Math.abs(previousGeometry.center - next.center) < 0.5) {
    apply(indicator, next)
    previousGeometry = next
    return
  }

  const direction = next.center > previousGeometry.center ? 'right' : 'left'
  const stretchLeft = direction === 'right' ? previousGeometry.left : next.left
  const stretchRight = direction === 'right' ? next.right : previousGeometry.right
  const stretchWidth = Math.max(2, stretchRight - stretchLeft)

  gsap.set(indicator, {
    left: previousGeometry.left,
    width: previousGeometry.width,
    opacity: 1,
  })
  gsap
    .timeline({ defaults: { overwrite: 'auto' } })
    .to(indicator, {
      left: stretchLeft,
      width: stretchWidth,
      duration: 0.14,
      ease: 'power2.out',
    })
    .to(indicator, {
      left: next.left,
      width: next.width,
      duration: 0.17,
      ease: 'power3.inOut',
    })

  previousGeometry = next
}

function scheduleSync(animate: boolean): void {
  syncAnimate = syncAnimate || animate
  void nextTick(() => {
    if (syncFrame !== null) return
    syncFrame = window.requestAnimationFrame(() => {
      const shouldAnimate = syncAnimate
      syncAnimate = false
      syncFrame = null
      syncIndicator(shouldAnimate)
    })
  })
}

watch(active, () => scheduleSync(true))
watch(() => downloads.activeTasks.length, () => scheduleSync(false))

onMounted(() => {
  scheduleSync(false)
  window.addEventListener('resize', () => scheduleSync(false))
  resizeObserver = new ResizeObserver(() => scheduleSync(false))
  if (pivotLinksRef.value) resizeObserver.observe(pivotLinksRef.value)
  void document.fonts?.ready.then(() => scheduleSync(false))
})

onBeforeUnmount(() => {
  if (syncFrame !== null) window.cancelAnimationFrame(syncFrame)
  resizeObserver?.disconnect()
  if (indicatorRef.value) gsap.killTweensOf(indicatorRef.value)
})

const profile = computed(() => account.state.account)
const accountName = computed(() => profile.value?.name || '账号')
const accountInitial = computed(() =>
  (profile.value?.name || 'R').slice(0, 1).toUpperCase(),
)
const skinUrl = computed(() => profile.value?.skinUrl || '')
const worldActive = computed(() => route.path.startsWith('/instances'))
const tasksActive = computed(
  () => route.path.startsWith('/tasks') || route.path.startsWith('/logs'),
)
const accountActive = computed(() => route.path.startsWith('/account'))

function go(path: string): void {
  if (route.path !== path) void router.push(path)
}
</script>

<template>
  <nav class="top-pivot" aria-label="主导航">
    <div ref="pivotLinksRef" class="pivot-links">
      <span ref="indicatorRef" class="pivot-indicator" aria-hidden="true" />
      <button
        v-for="(item, index) in items"
        :key="item.id"
        :ref="(element) => setLinkRef(element as Element | null, index)"
        type="button"
        class="pivot-link"
        :class="{ active: active === item.id }"
        :aria-current="active === item.id ? 'page' : undefined"
        @click="go(item.to)"
      >
        <FluentIcon :icon="item.icon" :width="16" />
        <span>{{ item.label }}</span>
        <span
          v-if="item.id === 'download' && downloads.activeTasks.length"
          class="pivot-badge"
        >
          {{ downloads.activeTasks.length }}
        </span>
      </button>
    </div>

    <div class="pivot-actions">
      <button
        type="button"
        class="pivot-action"
        :class="{ active: worldActive }"
        :aria-current="worldActive ? 'page' : undefined"
        title="世界"
        @click="go('/instances')"
      >
        <FluentIcon icon="apps-list-20-regular" :width="15" />
        <span class="action-label">世界</span>
      </button>
      <button
        type="button"
        class="pivot-action"
        :class="{ active: tasksActive }"
        :aria-current="tasksActive ? 'page' : undefined"
        title="任务"
        @click="go('/tasks')"
      >
        <FluentIcon icon="task-list-20-regular" :width="15" />
        <span class="action-label">任务</span>
        <span v-if="tasks.activeCount" class="action-badge">{{ tasks.activeCount }}</span>
      </button>
      <button
        type="button"
        class="pivot-action account"
        :class="{ connected: account.state.connected, active: accountActive }"
        :aria-current="accountActive ? 'page' : undefined"
        title="账号"
        @click="go('/account')"
      >
        <span class="account-avatar">
          <img v-if="skinUrl" :src="skinUrl" alt="" />
          <span v-else>{{ accountInitial }}</span>
        </span>
        <span class="action-label">{{ accountName }}</span>
      </button>
    </div>
  </nav>
</template>

<style scoped>
.top-pivot {
  position: relative;
  z-index: 15;
  flex: 0 0 46px;
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 0 16px;
  border-bottom: 1px solid var(--border-subtle);
  background: color-mix(in srgb, var(--bg-card-solid) 76%, var(--bg-base));
  backdrop-filter: var(--app-bg-blur-filter, none);
  user-select: none;
}

.pivot-links {
  position: relative;
  display: flex;
  align-items: center;
  gap: 2px;
  height: 100%;
}

.pivot-link {
  position: relative;
  height: 34px;
  display: inline-flex;
  align-items: center;
  gap: 7px;
  padding: 0 13px;
  border: 0;
  border-radius: 8px;
  background: transparent !important;
  box-shadow: none;
  appearance: none;
  -webkit-appearance: none;
  color: var(--text-secondary);
  font-size: 12.5px;
  font-weight: 500;
  cursor: pointer;
  transition: color 0.16s ease;
}

.pivot-link:hover,
.pivot-link:focus,
.pivot-link:active,
.pivot-link.active {
  color: var(--accent);
  background: transparent !important;
  box-shadow: none;
}

.pivot-link:not(.active):hover {
  color: var(--text-primary);
}

.pivot-badge {
  min-width: 15px;
  height: 15px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0 4px;
  border-radius: 999px;
  background: var(--accent);
  color: #fff;
  font-size: 9px;
  font-weight: 700;
}

.pivot-indicator {
  position: absolute;
  left: 0;
  bottom: 0;
  width: 0;
  height: 2px;
  border-radius: 2px;
  background: linear-gradient(
    90deg,
    var(--accent),
    color-mix(in srgb, var(--accent) 35%, #c9a7ff)
  );
  opacity: 0;
  pointer-events: none;
}

.pivot-actions {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 4px;
}

.pivot-action {
  height: 30px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 0 9px;
  border: 1px solid transparent;
  border-radius: 8px;
  background: transparent;
  color: var(--text-muted);
  font-size: 11.5px;
  cursor: pointer;
  transition: background 0.16s ease, color 0.16s ease;
}

.pivot-action:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.pivot-action.active {
  color: var(--accent);
  background: transparent;
}

.pivot-action.account.active {
  border-color: color-mix(in srgb, var(--accent) 34%, var(--border-subtle));
  background: transparent;
}

.pivot-action.account {
  margin-left: 2px;
  padding: 0 8px 0 4px;
  border-color: var(--border-subtle);
  color: var(--text-secondary);
}

.pivot-action.account.connected {
  border-color: color-mix(in srgb, var(--accent) 24%, var(--border-subtle));
  background: color-mix(in srgb, var(--accent) 6%, transparent);
  color: var(--accent);
}

.account-avatar {
  width: 24px;
  height: 24px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border-radius: 7px;
  background: linear-gradient(145deg, var(--accent), color-mix(in srgb, var(--accent) 42%, #ffd4e8));
  color: #fff;
  font-size: 10.5px;
  font-weight: 700;
}

.account-avatar img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  image-rendering: pixelated;
}

.action-badge {
  min-width: 15px;
  height: 15px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0 4px;
  border-radius: 999px;
  background: var(--accent);
  color: #fff;
  font-size: 9.5px;
  font-weight: 700;
}

@media (max-width: 720px) {
  .action-label {
    display: none;
  }

  .pivot-action {
    padding: 0 6px;
  }

  .pivot-action.account {
    padding: 0 6px 0 4px;
  }
}

@media (max-width: 640px) {
  .top-pivot {
    padding: 0 10px;
    gap: 6px;
  }

  .pivot-link {
    padding: 0 9px;
    gap: 5px;
  }

  .pivot-link span {
    display: none;
  }
}
</style>
