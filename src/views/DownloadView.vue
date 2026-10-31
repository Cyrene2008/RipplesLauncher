<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import {
  FluentButton,
  FluentCard,
  FluentIcon,
  FluentInfoBar,
  FluentSelect,
  FluentTextBox,
} from 'vue-fluent-widgets'
import SideDock from '@/components/SideDock.vue'
import { bridge } from '@/lib/bridge'
import { useAppStore } from '@/stores/app'
import { useDownloadStore } from '@/stores/download'
import { useSettingsStore } from '@/stores/settings'
import type { VersionCatalog, VersionSummary } from '@/types'

const app = useAppStore()
const downloads = useDownloadStore()
const settings = useSettingsStore()
const router = useRouter()

const categories = [
  { id: 'vanilla', label: '原版游戏', icon: 'globe-20-regular' },
  { id: 'mod', label: 'Mod', icon: 'apps-20-regular' },
  { id: 'modpack', label: '整合包', icon: 'library-20-regular' },
  { id: 'datapack', label: '数据包', icon: 'document-text-20-regular' },
  { id: 'resourcepack', label: '资源包', icon: 'image-20-regular' },
  { id: 'shader', label: '光影包', icon: 'weather-sunny-20-regular' },
]

const active = ref('vanilla')
const search = ref('')
const gameVersion = ref('')
const source = ref('all')
const type = ref('all')
const catalog = ref<VersionCatalog | null>(null)
const catalogLoading = ref(false)
const catalogError = ref('')

const gameDirLabel = computed(() => settings.gameDirectory || '默认的 .minecraft')

const sourceOptions = [
  { label: '全部来源', value: 'all' },
  { label: 'Modrinth', value: 'modrinth' },
  { label: 'CurseForge', value: 'curseforge' },
]

const typeOptions = [
  { label: '全部类型', value: 'all' },
  { label: '优化', value: 'optimization' },
  { label: '实用', value: 'utility' },
  { label: '装饰', value: 'decoration' },
  { label: '库', value: 'library' },
]

const category = computed(() => categories.find((item) => item.id === active.value) ?? categories[0])
const isVanilla = computed(() => active.value === 'vanilla')

const latestRelease = computed<VersionSummary | undefined>(() =>
  catalog.value?.versions.find((version) => version.id === catalog.value?.latestRelease),
)
const latestSnapshot = computed<VersionSummary | undefined>(() =>
  catalog.value?.versions.find((version) => version.id === catalog.value?.latestSnapshot),
)

const versionGroups = computed(() => {
  const versions = catalog.value?.versions ?? []
  const release = versions.filter((version) => version.kind === 'release')
  const snapshot = versions.filter((version) => version.kind === 'snapshot')
  const old = versions.filter(
    (version) => version.kind === 'old_beta' || version.kind === 'old_alpha',
  )
  return [
    { id: 'release', label: '正式版', items: release },
    { id: 'snapshot', label: '预览版', items: snapshot },
    { id: 'old', label: '远古版', items: old },
  ].filter((group) => group.items.length > 0)
})

function formatDate(value: string): string {
  if (!value) return ''
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return ''
  return date.toLocaleDateString('zh-CN', {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
  })
}

async function loadCatalog(): Promise<void> {
  catalogLoading.value = true
  catalogError.value = ''
  try {
    catalog.value = await bridge.fetchVanillaCatalog()
  } catch (error) {
    catalogError.value = error instanceof Error ? error.message : String(error)
  } finally {
    catalogLoading.value = false
  }
}

function formatBytes(value: number): string {
  if (!value) return '0 B'
  if (value >= 1024 * 1024 * 1024) return `${(value / 1024 / 1024 / 1024).toFixed(1)} GB`
  if (value >= 1024 * 1024) return `${(value / 1024 / 1024).toFixed(1)} MB`
  if (value >= 1024) return `${(value / 1024).toFixed(0)} KB`
  return `${value} B`
}

function percent(task: { doneBytes: number; totalBytes: number }): number {
  if (!task.totalBytes) return 0
  return Math.min(100, (task.doneBytes / task.totalBytes) * 100)
}

async function installVersion(version: VersionSummary | undefined): Promise<void> {
  if (!version) return
  try {
    await downloads.start(settings.gameDirectory, version.id)
    app.setNotice({
      severity: 'info',
      title: '开始铺行囊了',
      message: `${version.id} 会从官方源下载到 ${gameDirLabel.value}。`,
    })
  } catch (error) {
    app.setNotice({
      severity: 'error',
      title: '这一步没有迈出去',
      message: error instanceof Error ? error.message : String(error),
    })
  }
}

onMounted(() => {
  void loadCatalog()
  void downloads.initialize()
})

const categoryTitle = computed(() => {
  if (isVanilla.value) return '原版游戏'
  return `${category.value.label}下载`
})

const categoryLead = computed(() => {
  if (isVanilla.value) return '从官方版本列表里挑一个世界，人家替你铺好行囊。'
  if (active.value === 'mod') return '在 Modrinth 和 CurseForge 里一起找，挑一个适合当前世界的版本。'
  if (active.value === 'modpack') return '把一整套世界收进来，不用自己一件件挑。'
  if (active.value === 'shader') return '给世界换一层光，先看看它和你的版本合不合拍。'
  return '让世界多一点颜色、声音或规则。'
})
</script>

<template>
  <div class="download-shell">
    <SideDock
      v-model="active"
      title="下载"
      :items="categories"
    >
      <template #footer>
        <div class="dock-note">
          <FluentIcon icon="shield-checkmark-20-regular" :width="14" />
          <span>官方源 · 加速下载</span>
        </div>
      </template>
    </SideDock>

    <div class="download-content">
      <header class="download-head">
        <div>
          <div class="download-eyebrow">DOWNLOAD · 官方源</div>
          <h1>{{ categoryTitle }}</h1>
          <p>{{ categoryLead }}</p>
        </div>
        <span class="rl-chip accent">官方源</span>
      </header>

      <div class="install-target">
        <FluentIcon icon="folder-20-regular" :width="14" />
        <span>安装到：{{ gameDirLabel }}</span>
        <FluentButton variant="subtle" size="sm" @click="router.push('/settings')">去设置</FluentButton>
      </div>

      <FluentInfoBar
        :severity="catalogError ? 'error' : 'info'"
        :title="catalogError ? '官方列表没有回来' : catalog ? '官方列表已经接上' : '正在读取官方列表'"
        :message="
          catalogError
            ? catalogError
            : catalog
              ? '官方版本列表已经接上；下载会从官方源直接开始，校验完再放进世界。'
              : '正在从 Mojang 官方源读取版本列表……'
        "
        :closable="false"
      />
      <div v-if="catalogError" class="catalog-retry">
        <FluentButton variant="secondary" size="sm" @click="loadCatalog">
          再试一次
        </FluentButton>
      </div>

      <FluentCard v-if="downloads.activeTasks.length" class="download-panel">
        <div class="panel-head compact">
          <div>
            <div class="panel-kicker">正在下载</div>
            <h2>人家在铺行囊</h2>
          </div>
          <FluentIcon icon="arrow-download-20-regular" :width="20" class="panel-icon" />
        </div>
        <div class="download-task-list">
          <div v-for="task in downloads.activeTasks" :key="task.taskId" class="download-task">
            <div class="download-task-head">
              <span>{{ task.versionId }} · {{ task.label }}</span>
              <span>{{ formatBytes(task.doneBytes) }} / {{ formatBytes(task.totalBytes) }}</span>
            </div>
            <div class="progress-track">
              <div class="progress-fill" :style="{ width: `${percent(task)}%` }" />
            </div>
            <div class="download-task-foot">
              <span>{{ task.doneFiles }} / {{ task.totalFiles }} 个文件</span>
              <FluentButton variant="subtle" size="sm" @click="downloads.cancel(task.taskId)">
                停下
              </FluentButton>
            </div>
          </div>
        </div>
      </FluentCard>

      <template v-if="isVanilla">
        <div v-if="latestRelease || latestSnapshot" class="latest-grid">
          <FluentCard v-if="latestRelease" class="latest-card release">
            <div class="latest-top">
              <span class="latest-label">最新正式版</span>
              <FluentIcon icon="checkmark-circle-20-regular" :width="17" />
            </div>
            <strong>{{ latestRelease.id }}</strong>
            <span class="latest-date">{{ formatDate(latestRelease.releaseTime) }}</span>
            <FluentButton variant="primary" size="sm" @click="installVersion(latestRelease)">
              安装 {{ latestRelease.id }}
            </FluentButton>
          </FluentCard>
          <FluentCard v-if="latestSnapshot" class="latest-card snapshot">
            <div class="latest-top">
              <span class="latest-label">最新预览版</span>
              <FluentIcon icon="beaker-20-regular" :width="17" />
            </div>
            <strong>{{ latestSnapshot.id }}</strong>
            <span class="latest-date">{{ formatDate(latestSnapshot.releaseTime) }}</span>
            <FluentButton variant="secondary" size="sm" @click="installVersion(latestSnapshot)">
              安装 {{ latestSnapshot.id }}
            </FluentButton>
          </FluentCard>
        </div>

        <FluentCard v-if="catalogLoading && !catalog" class="download-panel latest-panel">
          <div class="panel-head compact">
            <div>
              <div class="panel-kicker">最新版本</div>
              <h2>正在读官方列表……</h2>
            </div>
            <FluentIcon icon="globe-20-regular" :width="20" class="panel-icon" />
          </div>
          <div class="version-skeleton">
            <div class="skeleton-row">
              <span class="skeleton-block" />
              <div class="skeleton-copy">
                <span class="skeleton-line wide" />
                <span class="skeleton-line" />
              </div>
              <span class="skeleton-pill" />
            </div>
            <div class="skeleton-row">
              <span class="skeleton-block" />
              <div class="skeleton-copy">
                <span class="skeleton-line wide" />
                <span class="skeleton-line" />
              </div>
              <span class="skeleton-pill" />
            </div>
          </div>
        </FluentCard>

        <div v-if="versionGroups.length" class="version-groups">
          <FluentCard v-for="group in versionGroups" :key="group.id" class="version-group">
            <div class="version-group-head">
              <span>{{ group.label }}</span>
              <span class="version-count">{{ group.items.length }}</span>
            </div>
            <div class="version-list">
              <div v-for="version in group.items.slice(0, 8)" :key="version.id" class="version-row">
                <span class="version-id">{{ version.id }}</span>
                <span class="version-date">{{ formatDate(version.releaseTime) }}</span>
                <button type="button" class="version-install" @click="installVersion(version)">
                  安装
                </button>
              </div>
            </div>
            <p v-if="group.items.length > 8" class="version-more">
              还有 {{ group.items.length - 8 }} 个版本，先把常用的放在前面。
            </p>
          </FluentCard>
        </div>

        <FluentCard v-if="!catalogLoading && !catalogError && !versionGroups.length" class="download-panel empty-panel">
          <div class="empty-art">
            <FluentIcon icon="globe-20-regular" :width="28" />
          </div>
          <h2>官方列表暂时是空的</h2>
          <p>等一会儿再试一次，或者去「更多」看看别的东西。</p>
        </FluentCard>
      </template>

      <template v-else>
        <FluentCard class="download-panel search-panel">
          <div class="search-grid">
            <label class="search-field">
              <span>名称</span>
              <FluentTextBox v-model="search" placeholder="想找什么？" clearable />
            </label>
            <label class="search-field">
              <span>版本</span>
              <FluentTextBox v-model="gameVersion" placeholder="全部（也可以自己填）" clearable />
            </label>
            <label class="search-field">
              <span>来源</span>
              <FluentSelect v-model="source" :options="sourceOptions" />
            </label>
            <label v-if="active === 'mod'" class="search-field">
              <span>类型</span>
              <FluentSelect v-model="type" :options="typeOptions" />
            </label>
          </div>
          <div class="search-actions">
            <FluentButton variant="primary">
              <FluentIcon icon="search-20-regular" :width="15" />
              搜索
            </FluentButton>
            <FluentButton variant="subtle" @click="search = ''; gameVersion = ''; source = 'all'; type = 'all'">
              重置条件
            </FluentButton>
          </div>
        </FluentCard>

        <FluentCard class="download-panel empty-panel">
          <div class="empty-art">
            <FluentIcon :icon="category.icon" :width="28" />
          </div>
          <h2>列表还没有接上</h2>
          <p>
            Modrinth 和 CurseForge 的结果会一起出现在这里；搜索、版本筛选和安装按钮都会跟着回来。
          </p>
          <div class="empty-chips">
            <span class="rl-chip">Modrinth</span>
            <span class="rl-chip">CurseForge</span>
            <span class="rl-chip accent">官方源</span>
          </div>
        </FluentCard>
      </template>
    </div>
  </div>
</template>

<style scoped>
.download-shell {
  display: flex;
  min-height: 100%;
}

.download-content {
  flex: 1;
  min-width: 0;
  padding: 26px 30px 38px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.download-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 18px;
}

.download-eyebrow {
  color: var(--accent);
  font-size: 10px;
  font-weight: 650;
  letter-spacing: 0.16em;
}

.download-head h1 {
  margin: 6px 0 5px;
  font-size: 28px;
  font-weight: 700;
  color: var(--text-primary);
}

.download-head p {
  color: var(--text-muted);
  font-size: 12.5px;
}

.download-panel {
  padding: 20px;
}

.install-target {
  display: flex;
  align-items: center;
  gap: 7px;
  margin-top: -6px;
  color: var(--text-muted);
  font-size: 10.5px;
}

.install-target .fluent-button {
  height: 24px;
}

.download-task-list {
  display: flex;
  flex-direction: column;
  gap: 14px;
  margin-top: 14px;
}

.download-task {
  padding: 12px 14px;
  border: 1px solid var(--border-subtle);
  border-radius: 12px;
  background: color-mix(in srgb, var(--bg-card-solid) 60%, transparent);
}

.download-task-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  color: var(--text-secondary);
  font-size: 11.5px;
}

.download-task-head span:last-child {
  color: var(--text-muted);
  font-size: 10.5px;
}

.progress-track {
  height: 6px;
  margin: 9px 0 7px;
  overflow: hidden;
  border-radius: 999px;
  background: var(--bg-hover);
}

.progress-fill {
  height: 100%;
  border-radius: 999px;
  background: linear-gradient(90deg, var(--accent), #c9a7ff);
  transition: width 0.25s ease;
}

.download-task-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  color: var(--text-muted);
  font-size: 10.5px;
}

.latest-card .fluent-button {
  align-self: flex-start;
  margin-top: 10px;
}

.version-install {
  padding: 3px 7px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--accent);
  font-size: 10.5px;
  font-weight: 600;
  cursor: pointer;
}

.version-install:hover {
  background: var(--bg-hover);
}

.catalog-retry {
  display: flex;
  justify-content: flex-end;
  margin-top: -8px;
}

.latest-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 14px;
}

.latest-card {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 20px;
  border-top: 3px solid transparent;
}

.latest-card.release {
  border-top-color: var(--accent);
}

.latest-card.snapshot {
  border-top-color: color-mix(in srgb, var(--accent) 34%, #c9a7ff);
}

.latest-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  color: var(--accent);
  font-size: 10.5px;
  font-weight: 650;
  letter-spacing: 0.08em;
}

.latest-card strong {
  color: var(--text-primary);
  font-size: 27px;
  line-height: 1.1;
}

.latest-date {
  color: var(--text-muted);
  font-size: 11px;
}

.latest-state {
  margin-top: 8px;
  color: var(--accent);
  font-size: 10.5px;
  font-weight: 600;
}

.version-count {
  min-width: 24px;
  height: 20px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0 7px;
  border-radius: 999px;
  background: var(--bg-hover);
  color: var(--text-muted);
  font-size: 10px;
  font-weight: 600;
}

.version-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  margin-top: 10px;
}

.version-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 6px 8px;
  border-radius: 7px;
  color: var(--text-secondary);
  font-size: 11.5px;
}

.version-row:nth-child(odd) {
  background: color-mix(in srgb, var(--bg-card-solid) 48%, transparent);
}

.version-id {
  font-weight: 550;
}

.version-date {
  color: var(--text-muted);
  font-size: 10.5px;
}

.version-more {
  margin-top: 8px;
  color: var(--text-muted);
  font-size: 10.5px;
}

.panel-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 14px;
}

.panel-head h2 {
  margin: 0;
  font-size: 16px;
  color: var(--text-primary);
}

.panel-icon {
  color: var(--accent);
}

.version-skeleton {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-top: 18px;
}

.skeleton-row {
  display: flex;
  align-items: center;
  gap: 13px;
  padding: 12px;
  border: 1px solid var(--border-subtle);
  border-radius: 12px;
  background: color-mix(in srgb, var(--bg-card-solid) 65%, transparent);
}

.skeleton-block {
  width: 34px;
  height: 34px;
  flex-shrink: 0;
  border-radius: 9px;
  background: var(--bg-hover);
}

.skeleton-copy {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 7px;
}

.skeleton-line {
  width: 42%;
  height: 7px;
  border-radius: 999px;
  background: var(--bg-hover);
}

.skeleton-line.wide {
  width: 62%;
}

.skeleton-pill {
  width: 54px;
  height: 20px;
  flex-shrink: 0;
  border-radius: 999px;
  background: var(--bg-hover);
}

.download-hint {
  margin-top: 12px;
  color: var(--text-muted);
  font-size: 11px;
}

.version-groups {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.version-group {
  padding: 16px 18px;
}

.version-group-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  color: var(--text-primary);
  font-size: 12.5px;
  font-weight: 600;
}

.version-group p {
  margin-top: 8px;
  color: var(--text-muted);
  font-size: 11px;
}

.search-panel {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.search-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr) minmax(0, 0.9fr) minmax(0, 0.8fr);
  gap: 14px;
  align-items: end;
}

.search-field {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}

.search-field > span {
  color: var(--text-secondary);
  font-size: 11px;
  font-weight: 600;
}

.search-actions {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

.empty-panel {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  padding: 46px 24px;
  text-align: center;
}

.empty-art {
  width: 54px;
  height: 54px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 16px;
  background: var(--rl-accent-soft);
  color: var(--accent);
}

.empty-panel h2 {
  margin: 2px 0 0;
  font-size: 16px;
  color: var(--text-primary);
}

.empty-panel p {
  max-width: 480px;
  color: var(--text-muted);
  font-size: 12px;
  line-height: 1.75;
}

.empty-chips {
  display: flex;
  gap: 7px;
  margin-top: 4px;
  flex-wrap: wrap;
  justify-content: center;
}

.dock-note {
  display: flex;
  align-items: center;
  gap: 6px;
  color: var(--text-muted);
  font-size: 10px;
  line-height: 1.5;
}

@media (max-width: 980px) {
  .search-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .version-groups {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 640px) {
  .download-content {
    padding: 20px 16px 30px;
  }

  .download-head {
    flex-direction: column;
  }

  .search-grid {
    grid-template-columns: 1fr;
  }
}
</style>
