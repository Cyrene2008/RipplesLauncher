<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { gsap } from 'gsap'
import { FluentIcon } from 'vue-fluent-widgets'

export interface SegmentItem {
  label: string
  value: string
  icon?: string
}

const props = defineProps<{
  modelValue: string
  items: SegmentItem[]
  ariaLabel?: string
}>()

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

interface HorizontalGeometry {
  left: number
  width: number
  center: number
  right: number
}


const controlRef = ref<HTMLElement | null>(null)
const indicatorRef = ref<HTMLElement | null>(null)
const itemRefs = ref<HTMLElement[]>([])
let previousGeometry: HorizontalGeometry | null = null
let resizeObserver: ResizeObserver | null = null
let syncFrame: number | null = null
let syncAnimate = false

function setItemRef(element: Element | null, index: number): void {
  if (element instanceof HTMLElement) itemRefs.value[index] = element
}

function measure(element: HTMLElement): HorizontalGeometry | null {
  const control = controlRef.value
  if (!control) return null
  const controlRect = control.getBoundingClientRect()
  const label = element.querySelector('span') as HTMLElement | null
  const rect = label?.getBoundingClientRect() ?? element.getBoundingClientRect()
  const left = rect.left - controlRect.left
  const width = Math.max(16, rect.width)
  return { left, width, center: left + width / 2, right: left + width }
}

function apply(indicator: HTMLElement, geometry: HorizontalGeometry): void {
  gsap.set(indicator, { left: geometry.left, width: geometry.width, opacity: 1 })
}

function syncIndicator(animate: boolean): void {
  const indicator = indicatorRef.value
  if (!indicator) return
  const index = props.items.findIndex((item) => item.value === props.modelValue)
  const element = itemRefs.value[index]
  if (!element) {
    gsap.to(indicator, { opacity: 0, duration: 0.12, ease: 'power2.out' })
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

  gsap.set(indicator, {
    left: previousGeometry.left,
    width: previousGeometry.width,
    opacity: 1,
  })
  gsap
    .timeline({ defaults: { overwrite: 'auto' } })
    .to(indicator, {
      left: stretchLeft,
      width: Math.max(2, stretchRight - stretchLeft),
      duration: 0.13,
      ease: 'power2.out',
    })
    .to(indicator, {
      left: next.left,
      width: next.width,
      duration: 0.16,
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
  resizeObserver = new ResizeObserver(() => scheduleSync(false))
  if (controlRef.value) resizeObserver.observe(controlRef.value)
  void document.fonts?.ready.then(() => scheduleSync(false))
})

onBeforeUnmount(() => {
  if (syncFrame !== null) window.cancelAnimationFrame(syncFrame)
  resizeObserver?.disconnect()
  if (indicatorRef.value) gsap.killTweensOf(indicatorRef.value)
})
</script>

<template>
  <div ref="controlRef" class="segmented-control" role="radiogroup" :aria-label="ariaLabel">
    <span ref="indicatorRef" class="segment-indicator" aria-hidden="true" />
    <button
      v-for="(item, index) in items"
      :key="item.value"
      :ref="(element) => setItemRef(element as Element | null, index)"
      type="button"
      class="segment"
      :class="{ selected: modelValue === item.value }"
      role="radio"
      :aria-checked="modelValue === item.value"
      @click="emit('update:modelValue', item.value)"
    >
      <FluentIcon v-if="item.icon" :icon="item.icon" :width="14" />
      <span>{{ item.label }}</span>
    </button>
  </div>
</template>

<style scoped>
.segmented-control {
  position: relative;
  display: flex;
  align-items: stretch;
  gap: 4px;
  width: 100%;
  border-bottom: 1px solid var(--border-subtle);
}

.segment {
  flex: 1 1 0;
  min-width: 0;
  height: 36px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  padding: 0 10px;
  border: 0;
  border-radius: 0;
  background: transparent !important;
  box-shadow: none;
  color: var(--text-muted);
  font-size: 11.5px;
  white-space: nowrap;
  cursor: pointer;
  transition: color 0.16s ease;
}

.segment:hover {
  color: var(--text-primary);
}

.segment.selected {
  color: var(--accent);
  font-weight: 600;
}

.segment span {
  overflow: hidden;
  text-overflow: ellipsis;
}

.segment-indicator {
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
</style>
