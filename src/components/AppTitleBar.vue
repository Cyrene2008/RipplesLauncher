<script setup lang="ts">
import { ref } from 'vue'
import { FluentIcon } from 'vue-fluent-widgets'
import { isTauri } from '@/lib/bridge'

const isDesktop = isTauri()
const maximized = ref(false)

async function withWindow(action: (win: import('@tauri-apps/api/window').Window) => Promise<void>) {
  if (!isDesktop) return
  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  await action(getCurrentWindow())
}

function minimize() {
  void withWindow((win) => win.minimize())
}

async function toggleMaximize() {
  await withWindow(async (win) => {
    await win.toggleMaximize()
    maximized.value = await win.isMaximized()
  })
}

function close() {
  void withWindow((win) => win.close())
}
</script>

<template>
  <header class="app-titlebar" data-tauri-drag-region @dblclick="toggleMaximize">
    <div class="titlebar-brand">
      <span class="brand-mark" aria-hidden="true">
        <span class="brand-ripple ripple-a" />
        <span class="brand-ripple ripple-b" />
        <span class="brand-core" />
      </span>
      <span class="brand-name">RipplesLauncher</span>
      <span class="brand-sub">涟漪启动器</span>
    </div>

    <div class="titlebar-drag" data-tauri-drag-region />

    <div class="titlebar-actions" @dblclick.stop>
      <span class="titlebar-hint">把故事留在本地</span>
      <template v-if="isDesktop">
        <button class="window-button" type="button" aria-label="最小化" @click.stop="minimize">
          <FluentIcon icon="subtract-16-regular" :width="15" />
        </button>
        <button class="window-button" type="button" aria-label="最大化" @click.stop="toggleMaximize">
          <FluentIcon :icon="maximized ? 'square-multiple-16-regular' : 'maximize-16-regular'" :width="14" />
        </button>
        <button class="window-button close" type="button" aria-label="关闭" @click.stop="close">
          <FluentIcon icon="dismiss-16-regular" :width="15" />
        </button>
      </template>
    </div>
  </header>
</template>

<style scoped>
.app-titlebar {
  position: relative;
  flex: 0 0 34px;
  display: flex;
  align-items: center;
  padding: 0 0 0 14px;
  border-bottom: 1px solid var(--border-strong);
  background: color-mix(in srgb, var(--bg-card) 88%, transparent);
  backdrop-filter: blur(24px);
  user-select: none;
  z-index: 20;
}

.titlebar-brand {
  display: flex;
  align-items: center;
  gap: 9px;
  pointer-events: none;
  z-index: 1;
}

.brand-mark {
  position: relative;
  width: 18px;
  height: 18px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.brand-core {
  width: 6px;
  height: 6px;
  border-radius: 999px;
  background: var(--accent);
  box-shadow: 0 0 10px color-mix(in srgb, var(--accent) 65%, transparent);
}

.brand-ripple {
  position: absolute;
  border: 1px solid color-mix(in srgb, var(--accent) 70%, transparent);
  border-radius: 999px;
  opacity: 0.7;
}

.ripple-a {
  width: 12px;
  height: 12px;
}

.ripple-b {
  width: 18px;
  height: 18px;
  opacity: 0.35;
}

.brand-name {
  font-size: 12.5px;
  font-weight: 600;
  letter-spacing: 0.2px;
  color: var(--text-primary);
}

.brand-sub {
  font-size: 11px;
  color: var(--text-muted);
}

.titlebar-drag {
  position: absolute;
  inset: 0;
  z-index: 0;
}

.titlebar-actions {
  margin-left: auto;
  display: flex;
  align-items: center;
  height: 100%;
  z-index: 2;
}

.titlebar-hint {
  font-size: 11px;
  color: var(--text-muted);
  margin-right: 12px;
  opacity: 0.75;
}

.window-button {
  width: 46px;
  height: 34px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 0;
  background: transparent;
  color: var(--text-primary);
  cursor: pointer;
  transition: background 0.15s ease, color 0.15s ease;
}

.window-button:hover {
  background: var(--bg-hover);
}

.window-button.close:hover {
  background: #c42b1c;
  color: #fff;
}
</style>
