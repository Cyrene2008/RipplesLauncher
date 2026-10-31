<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { RouterView } from 'vue-router'
import { convertFileSrc } from '@tauri-apps/api/core'
import { FluentIcon, FluentMediaPlayer } from 'vue-fluent-widgets'
import AppTitleBar from '@/components/AppTitleBar.vue'
import TopPivot from '@/components/TopPivot.vue'
import defaultMusic from '@/assets/audio/loop.wav'
import musicPoster from '@/assets/brand/cyrene-avatar.jpg'
import { isTauri } from '@/lib/bridge'
import { useAppStore } from '@/stores/app'
import { useSettingsStore } from '@/stores/settings'

const app = useAppStore()
const settings = useSettingsStore()
const musicPlaying = ref(false)
const musicOpen = ref(false)
const musicPlayerRef = ref<{
  play: () => Promise<boolean>
  pause: () => void
  el: HTMLElement | null
} | null>(null)

const backgroundUrl = computed(() => {
  const path = settings.backgroundImage.trim()
  if (!path) return ''
  if (/^(https?:|data:|asset:|blob:)/i.test(path)) return path
  return isTauri() ? convertFileSrc(path) : path
})

const musicUrl = computed(() => {
  const path = settings.musicPath.trim()
  if (!path) return defaultMusic
  if (/^(https?:|data:|asset:|blob:)/i.test(path)) return path
  return isTauri() ? convertFileSrc(path) : path
})

const musicTitle = computed(() => {
  const path = settings.musicPath.trim()
  if (!path) return 'loop'
  return path.split(/[\\/]/).pop() || '自定义音乐'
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

function musicElement(): HTMLMediaElement | null {
  return (
    (musicPlayerRef.value?.el?.querySelector('audio, video') as HTMLMediaElement | null) ??
    null
  )
}

function applyMusicVolume(): void {
  const element = musicElement()
  if (element) {
    element.volume = Math.min(1, Math.max(0, settings.musicVolume / 100))
  }
}

function canPlayMusic(): boolean {
  return (
    settings.musicEnabled &&
    app.launchState !== 'running' &&
    document.visibilityState !== 'hidden' &&
    document.hasFocus()
  )
}

async function playMusic(): Promise<void> {
  if (!canPlayMusic() || !musicPlayerRef.value) return
  applyMusicVolume()
  try {
    await musicPlayerRef.value.play()
  } catch {
    // Autoplay may be blocked until the first click.
  }
}

function pauseMusic(): void {
  musicPlayerRef.value?.pause()
}

function syncMusic(): void {
  if (canPlayMusic()) {
    void playMusic()
  } else {
    pauseMusic()
  }
}

function toggleMusic(): void {
  musicOpen.value = !musicOpen.value
  if (musicOpen.value) void playMusic()
}

function onMusicFocus(): void {
  syncMusic()
}

function onMusicBlur(): void {
  pauseMusic()
}

function onMusicVisibility(): void {
  syncMusic()
}

function unlockMusic(): void {
  if (settings.musicEnabled && document.hasFocus()) {
    void playMusic()
  }
}

watch(
  [
    () => settings.musicEnabled,
    () => settings.musicVolume,
    () => settings.musicLoop,
    () => app.launchState,
    musicUrl,
  ],
  async () => {
    await nextTick()
    applyMusicVolume()
    syncMusic()
  },
  { immediate: true },
)

onMounted(() => {
  window.addEventListener('focus', onMusicFocus)
  window.addEventListener('blur', onMusicBlur)
  document.addEventListener('visibilitychange', onMusicVisibility)
  document.addEventListener('pointerdown', unlockMusic, { once: true })
  void nextTick(() => {
    applyMusicVolume()
    syncMusic()
  })
})

onUnmounted(() => {
  window.removeEventListener('focus', onMusicFocus)
  window.removeEventListener('blur', onMusicBlur)
  document.removeEventListener('visibilitychange', onMusicVisibility)
  document.removeEventListener('pointerdown', unlockMusic)
  pauseMusic()
})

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
    <div v-show="musicOpen" class="mini-player-popover">
      <div class="mini-player-head">
        <span>背景音乐</span>
        <span class="mini-player-builtin">{{ settings.musicPath ? '自定义' : '内置 · 不可删除' }}</span>
        <button type="button" class="mini-player-close" title="收起播放器" @click="musicOpen = false">
          <FluentIcon icon="dismiss-16-regular" :width="13" />
        </button>
      </div>
      <FluentMediaPlayer
        ref="musicPlayerRef"
        :key="musicUrl"
        :src="musicUrl"
        type="audio"
        :poster="musicPoster"
        :title="musicTitle"
        artist="Cyrene"
        subtitle="RipplesLauncher · 背景音乐"
        :volume="settings.musicVolume / 100"
        :loop="settings.musicLoop"
        :show-minimize="true"
        :show-playback-rate="false"
        :show-picture-in-picture="false"
        :show-loop="true"
        @play="musicPlaying = true"
        @pause="musicPlaying = false"
        @minimize="musicOpen = false"
      />
    </div>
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
          v-if="settings.musicEnabled"
          class="music-toggle"
          type="button"
          :aria-label="musicOpen ? '收起背景音乐播放器' : '展开背景音乐播放器'"
          :title="musicOpen ? '把播放器轻轻收起来' : '打开背景音乐'"
          @click="toggleMusic"
        >
          <FluentIcon :icon="musicPlaying ? 'music-note-2-20-filled' : 'music-note-2-20-regular'" :width="14" />
          {{ musicPlaying ? '音乐在流' : '放点音乐' }}
        </button>

    </footer>

    <button
      v-if="settings.musicEnabled"
      class="music-fab"
      type="button"
      :class="{ live: musicPlaying }"
      :aria-label="musicOpen ? '收起背景音乐播放器' : '打开背景音乐播放器'"
      :title="musicOpen ? '收起播放器' : '打开背景音乐'"
      @click="toggleMusic"
    >
      <FluentIcon icon="music-note-2-20-filled" :width="18" />
    </button>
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

.music-fab {
  position: fixed;
  right: 18px;
  bottom: 44px;
  z-index: 61;
  width: 34px;
  height: 34px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 1px solid color-mix(in srgb, var(--accent) 24%, transparent);
  border-radius: 999px;
  background: color-mix(in srgb, var(--bg-card-solid) 82%, transparent);
  color: var(--accent);
  box-shadow: var(--shadow-8);
  cursor: pointer;
  backdrop-filter: var(--app-bg-blur-filter, none);
}

.music-fab.live {
  background: color-mix(in srgb, var(--accent) 16%, var(--bg-card-solid));
}

.mini-player-popover {
  position: fixed;
  right: 18px;
  bottom: 88px;
  z-index: 60;
  width: min(360px, calc(100vw - 36px));
  padding: 12px;
  border: 1px solid var(--border-strong);
  border-radius: 16px;
  background: color-mix(in srgb, var(--bg-card-solid) 94%, transparent);
  box-shadow: var(--shadow-8);
  backdrop-filter: var(--app-bg-blur-filter, none);
}

.mini-player-head {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 8px;
  color: var(--text-secondary);
  font-size: 11px;
  font-weight: 600;
}

.mini-player-builtin {
  flex: 1;
  color: var(--text-muted);
  font-size: 9.5px;
  font-weight: 400;
}

.mini-player-close {
  width: 24px;
  height: 24px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 0;
  border-radius: 7px;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
}

.mini-player-close:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.mini-player-popover :deep(.fluent-media-player) {
  width: 100%;
  max-height: 300px;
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
