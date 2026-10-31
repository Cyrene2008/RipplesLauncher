<script setup lang="ts">
import { computed } from 'vue'
import { RouterView } from 'vue-router'
import { FluentIcon, FluentNavigationView } from 'vue-fluent-widgets'
import AppTitleBar from '@/components/AppTitleBar.vue'
import { useAppStore } from '@/stores/app'

const app = useAppStore()

const menuItems = [
  { id: 'home', label: '首页', icon: 'home-20-regular', to: '/' },
  { id: 'instances', label: '世界', icon: 'apps-list-20-regular', to: '/instances' },
  { id: 'divider-1', type: 'separator' },
  { id: 'workspace-header', type: 'header', label: '只属于你的地方' },
  { id: 'logs', label: '心跳', icon: 'document-text-20-regular', to: '/logs' },
  { id: 'settings', label: '习惯', icon: 'settings-20-regular', to: '/settings' },
  { id: 'divider-2', type: 'separator' },
  { id: 'about', label: '关于人家', icon: 'info-20-regular', to: '/about' },
]

const statusLabel = computed(() => {
  if (app.launchState === 'preparing') return '人家在替你整理行囊……'
  if (app.launchState === 'launching') return '门正在轻轻打开……'
  if (app.launchState === 'running') return '故事正在发生'
  if (app.launchState === 'error') return '有一圈涟漪没有接稳……'
  return '只照顾你电脑里的世界'
})
</script>

<template>
  <div class="app-shell">
    <AppTitleBar />

    <div class="app-body">
      <FluentNavigationView
        :menu-items="menuItems"
        pane-title="涟漪启动器"
        :show-toggle-button="true"
        :compact-mode="false"
      >
        <RouterView v-slot="{ Component }">
          <Transition name="page-forward" mode="out-in">
            <component :is="Component" />
          </Transition>
        </RouterView>

        <template #footer>
          <div class="pane-status">
            <span class="status-orb" :class="{ active: app.launchState === 'running' }" />
            <div class="pane-status-copy">
              <span class="pane-status-title">{{ app.javaSummary }}</span>
              <span class="pane-status-sub">{{ app.instances.length }} 个本地世界</span>
            </div>
            <FluentIcon icon="checkmark-circle-20-regular" :width="18" class="pane-status-icon" />
          </div>
        </template>
      </FluentNavigationView>
    </div>

    <footer class="app-statusbar">
      <span class="statusbar-item">
        <span class="statusbar-dot" :class="{ live: app.launchState === 'running' }" />
        {{ statusLabel }}
      </span>
      <span class="statusbar-spacer" />
      <span class="statusbar-item muted">RipplesLauncher {{ app.appInfo?.version ?? '26.0.0' }}</span>
    </footer>
  </div>
</template>

<style scoped>
.app-shell {
  display: flex;
  flex-direction: column;
  height: 100vh;
  min-height: 0;
  overflow: hidden;
  background:
    radial-gradient(circle at 12% -10%, color-mix(in srgb, var(--accent) 18%, transparent), transparent 42%),
    radial-gradient(circle at 100% 0%, rgba(242, 167, 195, 0.16), transparent 36%),
    var(--bg-base);
}

.app-body {
  flex: 1;
  min-height: 0;
  display: flex;
}

.app-body :deep(.fluent-navigation-view) {
  flex: 1;
  min-height: 0;
}

.app-body :deep(.navigation-view-pane) {
  flex-basis: 248px;
  width: 248px;
  background: color-mix(in srgb, var(--bg-card) 86%, transparent);
  backdrop-filter: blur(24px);
}

.app-body :deep(.navigation-view-content) {
  min-width: 0;
  overflow: auto;
}

.app-statusbar {
  flex: 0 0 30px;
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 0 14px;
  border-top: 1px solid var(--border-strong);
  background: color-mix(in srgb, var(--bg-card) 80%, transparent);
  color: var(--text-muted);
  font-size: 12px;
  backdrop-filter: blur(20px);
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
  opacity: 0.8;
}

.statusbar-spacer {
  flex: 1;
}

.statusbar-dot,
.status-orb {
  width: 8px;
  height: 8px;
  border-radius: 999px;
  background: var(--accent);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 16%, transparent);
  flex-shrink: 0;
}

.statusbar-dot.live,
.status-orb.active {
  background: #59c98a;
  box-shadow: 0 0 0 3px rgba(89, 201, 138, 0.18);
  animation: pulse 1.8s ease-in-out infinite;
}

.pane-status {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  border-top: 1px solid var(--border-strong);
}

.pane-status-copy {
  display: flex;
  flex-direction: column;
  min-width: 0;
  flex: 1;
}

.pane-status-title {
  font-size: 12px;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.pane-status-sub {
  font-size: 11px;
  color: var(--text-muted);
}

.pane-status-icon {
  color: var(--accent);
  opacity: 0.8;
}

@keyframes pulse {
  0%, 100% { transform: scale(1); opacity: 1; }
  50% { transform: scale(0.82); opacity: 0.65; }
}
</style>
