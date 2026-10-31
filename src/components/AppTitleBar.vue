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
        <span class="brand-ring ring-a" />
        <span class="brand-ring ring-b" />
        <span class="brand-core" />
      </span>
      <span class="brand-name">RipplesLauncher</span>
      <span class="brand-divider" />
      <span class="brand-sub">涟漪启动器</span>
    </div>

    <div class="titlebar-drag" data-tauri-drag-region />

    <div class="titlebar-actions" @dblclick.stop>
      <span class="titlebar-hint">
        <FluentIcon icon="shield-checkmark-16-regular" :width="13" />
        本地优先
      </span>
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
  flex: 0 0 40px;
  display: flex;
  align-items: center;
  padding: 0 0 0 16px;
  border-bottom: 1px solid var(--border-subtle);
  background: color-mix(in srgb, var(--bg-card-solid) 68%, var(--bg-base));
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
  width: 20px;
  height: 20px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.brand-core {
  width: 7px;
  height: 7px;
  border-radius: 999px;
  background: var(--accent);
  box-shadow: 0 0 12px color-mix(in srgb, var(--accent) 52%, transparent);
}

.brand-ring {
  position: absolute;
  border: 1px solid color-mix(in srgb, var(--accent) 54%, transparent);
  border-radius: 999px;
}

.ring-a {
  width: 14px;
  height: 14px;
  opacity: 0.7;
}

.ring-b {
  width: 20px;
  height: 20px;
  opacity: 0.28;
}

.brand-name {
  font-size: 12.5px;
  font-weight: 650;
  letter-spacing: 0.1px;
  color: var(--text-primary);
}

.brand-divider {
  width: 1px;
  height: 12px;
  background: var(--border-strong);
  opacity: 0.55;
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
  display: inline-flex;
  align-items: center;
  gap: 5px;
  margin-right: 12px;
  padding: 4px 8px;
  border: 1px solid var(--border-subtle);
  border-radius: 999px;
  color: var(--text-muted);
  font-size: 10.5px;
}

.window-button {
  width: 46px;
  height: 40px;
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

@media (max-width: 720px) {
  .brand-sub,
  .brand-divider,
  .titlebar-hint {
    display: none;
  }
}
</style>
