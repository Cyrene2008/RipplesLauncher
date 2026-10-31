<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { RouterView } from 'vue-router'
import { convertFileSrc } from '@tauri-apps/api/core'
import { FluentIcon } from 'vue-fluent-widgets'
import AppTitleBar from '@/components/AppTitleBar.vue'
import TopPivot from '@/components/TopPivot.vue'
import { isTauri } from '@/lib/bridge'
import { useAppStore } from '@/stores/app'
import { useSettingsStore } from '@/stores/settings'

const app = useAppStore()
const settings = useSettingsStore()
const audioEl = ref<HTMLAudioElement | null>(null)
const musicPlaying = ref(false)

const backgroundUrl = computed(() => {
  const path = settings.backgroundImage.trim()
  if (!path) return ''
  if (/^(https?:|data:|asset:|blob:)/i.test(path)) return path
  return isTauri() ? convertFileSrc(path) : path
})

const musicUrl = computed(() => {
  const path = settings.musicPath.trim()
  if (!path) return ''
  if (/^(https?:|data:|asset:|blob:)/i.test(path)) return path
  return isTauri() ? convertFileSrc(path) : path
})

const hasBackground = computed(() => Boolean(backgroundUrl.value))
const shellStyle = computed(() => ({
  '--app-bg-image': backgroundUrl.value ? `url("${backgroundUrl.value}")` : 'none',
  '--app-bg-opacity': String(settings.backgroundOpacity / 100),
  '--app-window-opacity': String(settings.backgroundOpacity / 100),
  '--app-bg-blur': `${settings.backgroundBlur}px`,
  '--app-bg-blur-filter':
    settings.backgroundBlur > 0 ? `blur(${settings.backgroundBlur}px)` : 'none',
}))

async function playMusic(): Promise<void> {
  const audio = audioEl.value
  if (!audio || !musicUrl.value) return
  audio.volume = settings.musicVolume / 100
  try {
    await audio.play()
  } catch {
    // Autoplay may be blocked; the status bar button remains available.
  }
}

function toggleMusic(): void {
  const audio = audioEl.value
  if (!audio) return
  if (audio.paused) {
    void playMusic()
  } else {
    audio.pause()
  }
}

watch(
  musicUrl,
  async () => {
    await nextTick()
    const audio = audioEl.value
    if (!audio) return
    audio.volume = settings.musicVolume / 100
    if (settings.musicAutoplay && musicUrl.value) {
      void playMusic()
    }
  },
  { immediate: true },
)

watch(
  () => settings.musicVolume,
  (volume) => {
    if (audioEl.value) audioEl.value.volume = volume / 100
  },
)

const statusLabel = computed(() => {
  if (app.launchState === 'preparing') return '人家在替你整理行囊……'
  if (app.launchState === 'launching') return '门正在轻轻打开……'
  if (app.launchState === 'canceling') return '人家正在把门轻轻合上……'
  if (app.launchState === 'running') return app.launchStage || '故事正在发生'
  if (app.launchState === 'error') return '有一圈涟漪没有接稳……'
  return '只照顾你电脑里的世界'
})
</script>

<template>
  <div class="app-shell" :class="{ 'has-background': hasBackground }" :style="shellStyle">
    <audio
      v-if="musicUrl"
      ref="audioEl"
      :src="musicUrl"
      :loop="settings.musicLoop"
      preload="metadata"
      class="hidden-audio"
      @play="musicPlaying = true"
      @pause="musicPlaying = false"
    />
    <AppTitleBar />
    <TopPivot />

    <div class="app-body">
      <RouterView v-slot="{ Component }">
        <Transition name="page-forward" mode="out-in">
          <component :is="Component" />
        </Transition>
      </RouterView>
    </div>

    <footer class="app-statusbar">
        <span class="statusbar-item">
          <span class="statusbar-dot" :class="{ live: app.launchState === 'running' }" />
          {{ statusLabel }}
        </span>
        <span class="statusbar-spacer" />
        <button
          v-if="settings.musicPath"
          class="music-toggle"
          type="button"
          :aria-label="musicPlaying ? '暂停背景音乐' : '播放背景音乐'"
          :title="musicPlaying ? '让音乐先歇一会儿' : '放一点音乐'"
          @click="toggleMusic"
        >
          <FluentIcon :icon="musicPlaying ? 'pause-20-regular' : 'play-20-regular'" :width="14" />
          {{ musicPlaying ? '音乐在流' : '放点音乐' }}
        </button>

    </footer>
  </div>
</template>

<style scoped>
.app-shell {
  position: relative;
  display: flex;
  flex-direction: column;
  height: 100vh;
  min-height: 0;
  overflow: hidden;
  background-color: color-mix(
    in srgb,
    var(--bg-base) calc(var(--app-window-opacity, 0.7) * 100%),
    transparent
  );
  background-image:
    radial-gradient(circle at 18% -12%, rgba(232, 93, 158, 0.08), transparent 42%),
    radial-gradient(circle at 100% 0%, rgba(199, 125, 255, 0.05), transparent 34%);
}

.app-shell::before {
  content: '';
  position: fixed;
  inset: -30px;
  z-index: 0;
  pointer-events: none;
  background-image: var(--app-bg-image, none);
  background-position: center;
  background-size: cover;
  opacity: var(--app-bg-opacity, 0.7);
  filter: blur(var(--app-bg-blur, 0px));
  transition: opacity 0.3s ease;
}

.app-shell.has-background {
  --bg-card: rgba(255, 255, 255, 0.94);
  --bg-acrylic: rgba(255, 252, 254, 0.97);
  background-color: color-mix(
    in srgb,
    var(--bg-base) calc(var(--app-window-opacity, 0.7) * 100%),
    transparent
  );
}

.app-titlebar,
.app-body,
.app-statusbar {
  position: relative;
  z-index: 1;
}

.hidden-audio {
  display: none;
}

.music-toggle {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 0 4px;
  border: 0;
  background: transparent;
  color: var(--accent);
  font-size: 11.5px;
  cursor: pointer;
  white-space: nowrap;
}

.music-toggle:hover {
  text-decoration: underline;
}

.app-body {
  position: relative;
  flex: 1;
  min-height: 0;
  display: flex;
  overflow: hidden;
  isolation: isolate;
}

.app-body::before {
  content: '';
  position: absolute;
  inset: 0;
  z-index: 0;
  pointer-events: none;
  background: transparent;
}

.app-shell.has-background .app-body::before {
  background: color-mix(
    in srgb,
    var(--bg-base) calc(var(--app-window-opacity, 0.7) * 65%),
    transparent
  );
}

.app-body > * {
  position: relative;
  z-index: 1;
  flex: 1;
  min-width: 0;
}

.app-statusbar {
  flex: 0 0 30px;
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 0 16px;
  border-top: 1px solid var(--border-subtle);
  background: color-mix(in srgb, var(--bg-card-solid) 74%, transparent);
  color: var(--text-muted);
  font-size: 11.5px;
  backdrop-filter: var(--app-bg-blur-filter, none);
}

.statusbar-item {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  min-width: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.statusbar-item.muted {
  color: var(--text-muted);
  opacity: 0.78;
}

.hotkey-hint {
  opacity: 0.58;
}

.statusbar-spacer {
  flex: 1;
}

.statusbar-dot,
.status-orb {
  width: 7px;
  height: 7px;
  border-radius: 999px;
  background: var(--accent);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 12%, transparent);
  flex-shrink: 0;
}

.statusbar-dot.live,
.status-orb.active {
  background: #3fbf8a;
  box-shadow: 0 0 0 3px rgba(63, 191, 138, 0.14);
  animation: pulse 1.8s ease-in-out infinite;
}

.pane-status {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px 14px;
  border-top: 1px solid var(--border-subtle);
}

.pane-status-copy {
  display: flex;
  flex-direction: column;
  min-width: 0;
  flex: 1;
}

.pane-status-title {
  font-size: 11.5px;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.pane-status-sub {
  font-size: 10.5px;
  color: var(--text-muted);
}

.pane-status-icon {
  color: var(--accent);
  opacity: 0.72;
}

@keyframes pulse {
  0%, 100% { transform: scale(1); opacity: 1; }
  50% { transform: scale(0.82); opacity: 0.65; }
}

@media (max-width: 900px) {
  .app-body :deep(.navigation-view-pane) {
    flex-basis: 68px;
    width: 68px;
  }

  .hotkey-hint {
    display: none;
  }

  .app-body :deep(.menu-item-label),
  .app-body :deep(.menu-header),
  .app-body :deep(.menu-item-badge) {
    display: none;
  }

  .app-body :deep(.menu-item) {
    justify-content: center;
    padding: 0;
  }

  .app-body :deep(.pane-status-copy),
  .app-body :deep(.pane-status-icon) {
    display: none;
  }
}
</style>
