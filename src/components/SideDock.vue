<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { gsap } from 'gsap'
import { FluentIcon } from 'vue-fluent-widgets'

export interface DockItem {
  id: string
  label: string
  icon?: string
  badge?: string | number
}

const props = defineProps<{
  title?: string
  items: DockItem[]
  modelValue: string
}>()

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

interface VerticalGeometry {
  top: number
  height: number
  center: number
  bottom: number
}

const INDICATOR_HEIGHT = 20
const dockRef = ref<HTMLElement | null>(null)
const indicatorRef = ref<HTMLElement | null>(null)
const itemRefs = ref<HTMLElement[]>([])
let previousGeometry: VerticalGeometry | null = null
let resizeObserver: ResizeObserver | null = null
let syncFrame: number | null = null
let syncAnimate = false

function setItemRef(element: Element | null, index: number): void {
  if (element instanceof HTMLElement) itemRefs.value[index] = element
}

function select(id: string): void {
  emit('update:modelValue', id)
}

function targetElement(): HTMLElement | null {
  const index = props.items.findIndex((item) => item.id === props.modelValue)
  return itemRefs.value[index] ?? null
}

function measure(element: HTMLElement): VerticalGeometry | null {
  const dock = dockRef.value
  if (!dock) return null
  const dockRect = dock.getBoundingClientRect()
  const rect = element.getBoundingClientRect()
  const center = rect.top - dockRect.top + rect.height / 2
  const top = center - INDICATOR_HEIGHT / 2
  return { top, height: INDICATOR_HEIGHT, center, bottom: top + INDICATOR_HEIGHT }
}

function apply(indicator: HTMLElement, geometry: VerticalGeometry): void {
  gsap.set(indicator, { top: geometry.top, height: geometry.height, opacity: 1 })
}

function syncIndicator(animate: boolean): void {
  const indicator = indicatorRef.value
  if (!indicator) return
  const element = targetElement()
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

  const direction = next.center > previousGeometry.center ? 'down' : 'up'
  const stretchTop = direction === 'down' ? previousGeometry.top : next.top
  const stretchBottom = direction === 'down' ? next.bottom : previousGeometry.bottom
  const stretchHeight = Math.max(INDICATOR_HEIGHT, stretchBottom - stretchTop)

  gsap.set(indicator, {
    top: previousGeometry.top,
    height: previousGeometry.height,
    opacity: 1,
  })
  gsap
    .timeline({ defaults: { overwrite: 'auto' } })
    .to(indicator, {
      top: stretchTop,
      height: stretchHeight,
      duration: 0.14,
      ease: 'power2.out',
    })
    .to(indicator, {
      top: next.top,
      height: next.height,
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

watch(() => props.modelValue, () => scheduleSync(true))
watch(() => props.items.length, () => scheduleSync(false))

onMounted(() => {
  scheduleSync(false)
  window.addEventListener('resize', () => scheduleSync(false))
  resizeObserver = new ResizeObserver(() => scheduleSync(false))
  if (dockRef.value) resizeObserver.observe(dockRef.value)
  void document.fonts?.ready.then(() => scheduleSync(false))
})

onBeforeUnmount(() => {
  if (syncFrame !== null) window.cancelAnimationFrame(syncFrame)
  resizeObserver?.disconnect()
  if (indicatorRef.value) gsap.killTweensOf(indicatorRef.value)
})
</script>

<template>
  <aside ref="dockRef" class="side-dock">
    <span ref="indicatorRef" class="dock-indicator" aria-hidden="true" />
    <div v-if="title" class="dock-title">{{ title }}</div>
    <button
      v-for="(item, index) in items"
      :key="item.id"
      :ref="(element) => setItemRef(element as Element | null, index)"
      type="button"
      class="dock-item"
      :class="{ active: modelValue === item.id }"
      :aria-current="modelValue === item.id ? 'page' : undefined"
      @click="select(item.id)"
    >
      <FluentIcon v-if="item.icon" :icon="item.icon" :width="17" />
      <span class="dock-label">{{ item.label }}</span>
      <span v-if="item.badge" class="dock-badge">{{ item.badge }}</span>
    </button>
    <div class="dock-foot">
      <slot name="footer" />
    </div>
  </aside>
</template>

<style scoped>
.side-dock {
  position: relative;
  width: 190px;
  flex: 0 0 190px;
  height: 100%;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 14px 10px;
  border-right: 1px solid var(--border-subtle);
  background: color-mix(in srgb, var(--bg-card-solid) 66%, transparent);
  backdrop-filter: var(--app-bg-blur-filter, none);
  overflow-x: hidden;
  overflow-y: auto;
}

.dock-indicator {
  position: absolute;
  left: 0;
  top: 0;
  width: 3px;
  height: 20px;
  border-radius: 2px;
  background: var(--accent);
  opacity: 0;
  pointer-events: none;
}

.dock-title {
  padding: 4px 12px 10px;
  color: var(--text-muted);
  font-size: 10px;
  font-weight: 650;
  letter-spacing: 0.08em;
}

.dock-item {
  position: relative;
  width: 100%;
  height: 38px;
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 0 12px;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 12.5px;
  text-align: left;
  cursor: pointer;
  transition: background 0.16s ease, color 0.16s ease;
}

.dock-item:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.dock-item.active {
  background: transparent;
  color: var(--accent);
  font-weight: 600;
}

.dock-item.active:hover {
  background: var(--bg-hover);
  color: var(--accent);
}

.dock-label {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.dock-badge {
  margin-left: auto;
  min-width: 16px;
  height: 16px;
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

.dock-foot {
  margin-top: auto;
  padding: 12px 8px 2px;
}

@media (max-width: 780px) {
  .side-dock {
    width: 64px;
    flex-basis: 64px;
    padding: 10px 6px;
  }

  .dock-title,
  .dock-label,
  .dock-foot {
    display: none;
  }

  .dock-item {
    justify-content: center;
    padding: 0;
  }

  .dock-badge {
    position: absolute;
    top: 3px;
    right: 4px;
  }
}
</style>
