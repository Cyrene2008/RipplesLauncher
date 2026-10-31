<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watchEffect } from 'vue'
import { RouterView } from 'vue-router'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { FluentIcon, FluentInfoBar, FluentTheme } from 'vue-fluent-widgets'
import { isTauri, bridge } from '@/lib/bridge'
import { useAppStore } from '@/stores/app'
import { useAccountStore } from '@/stores/account'
import { useDownloadStore } from '@/stores/download'
import { useSettingsStore } from '@/stores/settings'
import { useHotkeys } from '@/composables/useHotkeys'
import { useFileDrop } from '@/composables/useFileDrop'

const app = useAppStore()
const account = useAccountStore()
const download = useDownloadStore()
const settings = useSettingsStore()
const theme = computed(() => settings.theme)
const accent = computed(() => settings.accentColor)

const systemDark = ref(false)
let media: MediaQueryList | null = null
const onSystemTheme = (event: MediaQueryListEvent): void => {
  systemDark.value = event.matches
}

const resolvedTheme = computed(() => {
  if (settings.theme === 'system') return systemDark.value ? 'dark' : 'light'
  return settings.theme
})

watchEffect(() => {
  document.body.dataset.rlTheme = resolvedTheme.value
  document.body.style.setProperty('--accent', accent.value)
  document.body.style.setProperty('--fluent-accent', accent.value)
})

useHotkeys()
const { dragging } = useFileDrop()

let heartbeatTimer: number | undefined

function blockContextMenu(event: MouseEvent): void {
  const target = event.target
  if (
    target instanceof HTMLElement &&
    target.closest('input, textarea, [contenteditable="true"]')
  ) {
    return
  }
  event.preventDefault()
}

onMounted(async () => {
  media = window.matchMedia('(prefers-color-scheme: dark)')
  systemDark.value = media.matches
  media.addEventListener('change', onSystemTheme)
  document.addEventListener('contextmenu', blockContextMenu)
  if (isTauri()) {
    heartbeatTimer = window.setInterval(() => {
      void bridge.webviewHeartbeat()
    }, 10_000)
    try {
      await getCurrentWebview().setZoom(1.07)
    } catch {
      // Zoom is a nicety; the launcher still works at 100%.
    }
  }
  await settings.hydrate()
  void download.initialize()
  if (settings.accountMode === 'microsoft') {
    void account.restore()
  }
  await app.initialize()
  void bridge.webviewHeartbeat()
})

onUnmounted(() => {
  media?.removeEventListener('change', onSystemTheme)
  document.removeEventListener('contextmenu', blockContextMenu)
  if (heartbeatTimer) window.clearInterval(heartbeatTimer)
})
</script>

<template>
  <FluentTheme
    :theme="theme"
    :material="settings.material"
    :accent-color="accent"
    locale="zh-CN"
  >
    <RouterView />

    <Transition name="drop-fade">
      <div v-if="dragging" class="drop-overlay">
        <div class="drop-card">
          <FluentIcon icon="arrow-upload-20-regular" :width="30" />
          <strong>把文件轻轻放进来吧</strong>
          <span>.jar / .litemod 放进当前世界的 mods；.zip / .mrpack 带到世界页导入。</span>
        </div>
      </div>
    </Transition>

    <Transition name="toast">
      <div
        v-if="app.notice"
        :key="`${app.notice.title}-${app.notice.message}`"
        class="global-toast"
        role="status"
        aria-live="polite"
      >
        <FluentInfoBar
          :severity="app.notice.severity"
          :title="app.notice.title"
          :message="app.notice.message"
          :closable="true"
          @close="app.clearNotice()"
        />
      </div>
    </Transition>
  </FluentTheme>
</template>

<style scoped>
.drop-overlay {
  position: fixed;
  inset: 0;
  z-index: 100;
  display: flex;
  align-items: center;
  justify-content: center;
  background: color-mix(in srgb, var(--accent) 7%, rgba(255, 255, 255, 0.42));
  backdrop-filter: blur(14px);
}

.drop-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  max-width: 420px;
  padding: 34px 42px;
  border: 1px dashed color-mix(in srgb, var(--accent) 38%, transparent);
  border-radius: 18px;
  background: color-mix(in srgb, var(--bg-card-solid) 88%, transparent);
  box-shadow: var(--shadow-8);
  color: var(--accent);
  text-align: center;
}

.drop-card strong {
  font-size: 17px;
  color: var(--text-primary);
}

.drop-card span {
  font-size: 11.5px;
  line-height: 1.7;
  color: var(--text-muted);
}

.global-toast {
  position: fixed;
  right: 20px;
  bottom: 46px;
  z-index: 110;
  width: min(380px, calc(100vw - 40px));
  filter: drop-shadow(0 12px 28px rgba(94, 44, 78, 0.12));
}

.drop-fade-enter-active,
.drop-fade-leave-active {
  transition: opacity 0.18s ease;
}

.drop-fade-enter-from,
.drop-fade-leave-to {
  opacity: 0;
}

.toast-enter-active,
.toast-leave-active {
  transition:
    opacity 0.22s ease,
    transform 0.22s cubic-bezier(0.22, 1, 0.36, 1);
}

.toast-enter-from,
.toast-leave-to {
  opacity: 0;
  transform: translateY(10px) scale(0.98);
}

@media (max-width: 720px) {
  .global-toast {
    right: 12px;
    bottom: 40px;
    width: calc(100vw - 24px);
  }

  .drop-card {
    margin: 0 18px;
    padding: 26px 24px;
  }
}
</style>
