<script setup lang="ts">
import { FluentIcon } from 'vue-fluent-widgets'

export interface DockItem {
  id: string
  label: string
  icon?: string
  badge?: string | number
}

defineProps<{
  title?: string
  items: DockItem[]
  modelValue: string
}>()

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

function select(id: string): void {
  emit('update:modelValue', id)
}
</script>

<template>
  <aside class="side-dock">
    <div v-if="title" class="dock-title">{{ title }}</div>
    <button
      v-for="item in items"
      :key="item.id"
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
  width: 190px;
  flex: 0 0 190px;
  height: 100%;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 14px 10px;
  border-right: 1px solid var(--border-subtle);
  background: color-mix(in srgb, var(--bg-card-solid) 45%, transparent);
  backdrop-filter: blur(18px);
  overflow-x: hidden;
  overflow-y: auto;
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

.dock-item.active::before {
  content: '';
  position: absolute;
  left: 0;
  top: 11px;
  bottom: 11px;
  width: 3px;
  border-radius: 2px;
  background: var(--accent);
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
