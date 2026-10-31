<script setup lang="ts">
import { FluentIcon } from 'vue-fluent-widgets'

export interface SegmentItem {
  label: string
  value: string
  icon?: string
}

defineProps<{
  modelValue: string
  items: SegmentItem[]
  ariaLabel?: string
}>()

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()
</script>

<template>
  <div class="segmented-control" role="radiogroup" :aria-label="ariaLabel">
    <button
      v-for="item in items"
      :key="item.value"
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
  display: flex;
  align-items: center;
  gap: 2px;
  width: 100%;
  padding: 3px;
  border: 1px solid var(--border-subtle);
  border-radius: 10px;
  background: color-mix(in srgb, var(--bg-card-solid) 62%, transparent);
}

.segment {
  flex: 1 1 0;
  min-width: 0;
  height: 31px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  padding: 0 10px;
  border: 0;
  border-radius: 7px;
  background: transparent;
  color: var(--text-muted);
  font-size: 11.5px;
  white-space: nowrap;
  cursor: pointer;
  transition: background 0.16s ease, color 0.16s ease;
}

.segment:hover {
  color: var(--text-primary);
  background: var(--bg-hover);
}

.segment.selected {
  background: var(--accent);
  color: #fff;
  font-weight: 600;
  box-shadow: 0 4px 12px -8px color-mix(in srgb, var(--accent) 70%, transparent);
}

.segment span {
  overflow: hidden;
  text-overflow: ellipsis;
}
</style>
