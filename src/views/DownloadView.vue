<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { open } from '@tauri-apps/plugin-dialog'
import {
  FluentButton,
  FluentCard,
  FluentIcon,
  FluentInfoBar,
  FluentComboBox,
  FluentTextBox,
} from 'vue-fluent-widgets'
import SideDock from '@/components/SideDock.vue'
import ModInstallDialog from '@/components/ModInstallDialog.vue'
import { bridge, isTauri } from '@/lib/bridge'
import { useAppStore } from '@/stores/app'
import { useDownloadStore } from '@/stores/download'
import { useSettingsStore } from '@/stores/settings'
import type {
  InstallProject,
  LoaderVersionInfo,
  ModrinthTranslation,
  VersionCatalog,
  VersionSummary,
} from '@/types'

const app = useAppStore()
const downloads = useDownloadStore()
const settings = useSettingsStore()
const router = useRouter()
const route = useRoute()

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
const source = ref('modrinth')
const type = ref('all')
const loader = ref('')
const catalog = ref<VersionCatalog | null>(null)
const catalogLoading = ref(false)
const catalogError = ref('')
const selectedVersion = ref<VersionSummary | null>(null)
const selectedLoader = ref('vanilla')
const loaderVersion = ref('')
const loaderVersions = ref<LoaderVersionInfo[]>([])
const loaderVersionsLoading = ref(false)
const loaderVersionError = ref('')
const optifineInstaller = ref('')
const optifinePickError = ref('')
const openGroups = ref<string[]>([])

const installLoaderOptions = [
  { id: 'vanilla', label: '原版', description: '只安装 Mojang 官方文件', icon: 'globe-20-regular' },
  { id: 'fabric', label: 'Fabric', description: '官方 meta · 轻量加载器', icon: 'apps-20-regular' },
  { id: 'quilt', label: 'Quilt', description: '官方 meta · Fabric 的远亲', icon: 'apps-20-regular' },
  {
    id: 'forge',
    label: 'Forge',
    description: '官方安装器 · 需要本机 Java',
    icon: 'apps-20-regular',
  },
  {
    id: 'neoforge',
    label: 'NeoForge',
    description: '官方安装器 · 需要本机 Java',
    icon: 'apps-20-regular',
  },
  {
    id: 'optifine',
    label: 'OptiFine',
    description: '选择本机官方安装器',
    icon: 'apps-20-regular',
  },
]
const hits = ref<InstallProject[]>([])
const totalHits = ref(0)
const searching = ref(false)
const searchError = ref('')
const hasSearched = ref(false)
const installOpen = ref(false)
const installProject = ref<InstallProject | null>(null)
const installKind = ref('mod')
const translations = ref<Record<string, ModrinthTranslation>>({})
const searchCache = new Map<
  string,
  { at: number; hits: InstallProject[]; totalHits: number }
>()

const gameDirLabel = computed(
  () =>
    app.activeInstance?.gameDir ||
    settings.gameDirectory ||
    '默认的 .minecraft',
)

const supportsLoaderVersion = computed(() =>
  ['fabric', 'quilt', 'forge', 'neoforge'].includes(selectedLoader.value),
)

const loaderVersionItems = computed(() =>
  loaderVersions.value.map((row) => ({
    label: row.label || row.version,
    value: row.version,
  })),
)

const installDisabled = computed(() => {
  if (!selectedVersion.value || downloads.starting) return true
  if (selectedLoader.value === 'optifine') return !optifineInstaller.value.trim()
  if (supportsLoaderVersion.value) {
    return loaderVersionsLoading.value || !loaderVersion.value
  }
  return false
})

let loaderVersionRequest = 0

async function refreshLoaderVersions(): Promise<void> {
  const version = selectedVersion.value
  const request = ++loaderVersionRequest
  loaderVersions.value = []
  loaderVersion.value = ''
  loaderVersionError.value = ''
  if (!version || !supportsLoaderVersion.value) return

  loaderVersionsLoading.value = true
  try {
    const rows = await bridge.listLoaderVersions(version.id, selectedLoader.value)
    if (request !== loaderVersionRequest) return
    loaderVersions.value = rows
    loaderVersion.value = (rows.find((row) => row.stable) ?? rows[0])?.version ?? ''
    if (!rows.length) {
      loaderVersionError.value = '这个加载器还没有给该游戏版本准备可选项。'
    }
  } catch (error) {
    if (request !== loaderVersionRequest) return
    loaderVersionError.value = error instanceof Error ? error.message : String(error)
  } finally {
    if (request === loaderVersionRequest) {
      loaderVersionsLoading.value = false
    }
  }
}

async function pickOptifineInstaller(): Promise<void> {
  optifinePickError.value = ''
  if (!isTauri()) {
    optifinePickError.value = '桌面端才会打开文件选择器；预览里可以直接填路径。'
    return
  }
  try {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [{ name: 'OptiFine 安装器', extensions: ['jar'] }],
    })
    if (typeof selected === 'string') {
      optifineInstaller.value = selected
    }
  } catch (error) {
    optifinePickError.value = error instanceof Error ? error.message : String(error)
  }
}

watch([selectedLoader, selectedVersion], () => {
  void refreshLoaderVersions()
})

const sourceOptions = [
  { label: 'Modrinth', value: 'modrinth' },
  { label: 'CurseForge（需要 API Key）', value: 'curseforge' },
]

const loaderOptions = [
  { label: '全部加载器', value: '' },
  { label: 'Fabric', value: 'fabric' },
  { label: 'Forge', value: 'forge' },
  { label: 'NeoForge', value: 'neoforge' },
  { label: 'Quilt', value: 'quilt' },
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
const showLoader = computed(() => active.value === 'mod' || active.value === 'modpack')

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

function formatDateTime(value: string): string {
  if (!value) return ''
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return ''
  return date.toLocaleString('zh-CN', {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  })
}

function selectVersion(version: VersionSummary): void {
  selectedVersion.value = version
  selectedLoader.value = 'vanilla'
}

function versionKindLabel(kind: string): string {
  if (kind === 'release') return '正式版'
  if (kind === 'snapshot') return '预览版'
  if (kind === 'old_beta') return '远古 Beta'
  if (kind === 'old_alpha') return '远古 Alpha'
  return kind
}

function backToVersions(): void {
  selectedVersion.value = null
}

function toggleGroup(id: string): void {
  openGroups.value = openGroups.value.includes(id)
    ? openGroups.value.filter((value) => value !== id)
    : [...openGroups.value, id]
}

function groupOpen(id: string): boolean {
  return openGroups.value.includes(id)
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

async function installVersion(version: VersionSummary | undefined): Promise<void> {
  if (!version) return
  const targetDir = app.activeInstance?.gameDir || settings.gameDirectory
  try {
    await downloads.start(targetDir, version.id, settings.downloadThreads)
    app.setNotice({
      severity: 'info',
      title: '开始铺行囊了',
      message: `${version.id} 会从官方源下载到 ${targetDir || '默认的 .minecraft'}。`,
    })
  } catch (error) {
    app.setNotice({
      severity: 'error',
      title: '这一步没有迈出去',
      message: error instanceof Error ? error.message : String(error),
    })
  }
}

async function installSelected(): Promise<void> {
  const version = selectedVersion.value
  if (!version) return
  if (selectedLoader.value === 'vanilla') {
    await installVersion(version)
    return
  }
  if (selectedLoader.value === 'optifine') {
    if (!optifineInstaller.value.trim()) {
      optifinePickError.value = '先选一份本机的 OptiFine 官方安装器，人家才知道要运行哪个。'
      return
    }
    try {
      await downloads.startOptifine({
        gameDir: app.activeInstance?.gameDir || settings.gameDirectory,
        gameVersion: version.id,
        installerPath: optifineInstaller.value.trim(),
        javaPath: settings.javaPath,
      })
      app.setNotice({
        severity: 'info',
        title: '人家去请 OptiFine 进门',
        message: `会在 ${version.id} 的世界里运行安装器；完成后记得刷新版本列表。`,
      })
    } catch (error) {
      app.setNotice({
        severity: 'error',
        title: 'OptiFine 没有装好',
        message: error instanceof Error ? error.message : String(error),
      })
    }
    return
  }
  const loader = installLoaderOptions.find((item) => item.id === selectedLoader.value)
  if (!loader) return
  try {
    await downloads.startLoader(
      app.activeInstance?.gameDir || settings.gameDirectory,
      version.id,
      selectedLoader.value,
      settings.javaPath,
      settings.downloadThreads,
      loaderVersion.value,
    )
    app.setNotice({
      severity: 'info',
      title: '人家去准备加载器',
      message: `${loader.label} ${loaderVersion.value} 会装在 ${version.id} 上；缺少的原版文件要先准备好。`,
    })
  } catch (error) {
    app.setNotice({
      severity: 'error',
      title: '加载器还没有装好',
      message: error instanceof Error ? error.message : String(error),
    })
  }
}

function formatCount(value: number): string {
  if (!value) return '0'
  if (value >= 1_000_000) return `${(value / 1_000_000).toFixed(1)}M`
  if (value >= 1_000) return `${(value / 1_000).toFixed(1)}K`
  return String(value)
}

function translatedSummary(hit: InstallProject): string {
  return translations.value[hit.projectId]?.translated || hit.description
}

async function loadTranslations(hits: InstallProject[]): Promise<void> {
  const ids = hits
    .filter((hit) => hit.source === 'modrinth')
    .map((hit) => hit.projectId)
  if (!ids.length) return
  try {
    const rows = await bridge.translateModrinth(ids)
    const next = { ...translations.value }
    for (const row of rows) {
      if (row.translated.trim()) next[row.projectId] = row
    }
    translations.value = next
  } catch {
    // Chinese summaries are optional; the original descriptions still work.
  }
}

async function runSearch(): Promise<void> {
  if (isVanilla.value) return

  const cacheKey = [
    source.value,
    active.value,
    search.value.trim().toLowerCase(),
    gameVersion.value,
    showLoader.value ? loader.value : '',
    active.value === 'mod' ? type.value : '',
  ].join('|')
  const cached = searchCache.get(cacheKey)
  if (cached && Date.now() - cached.at < 2 * 60 * 1000) {
    hits.value = cached.hits
    totalHits.value = cached.totalHits
    searchError.value = ''
    hasSearched.value = true
    return
  }

  searching.value = true
  searchError.value = ''
  hasSearched.value = true
  try {
    if (source.value === 'curseforge') {
      const result = await bridge.searchCurseForge({
        projectType: active.value,
        query: search.value,
        gameVersion: gameVersion.value,
        loader: showLoader.value ? loader.value : '',
        limit: 24,
      })
      hits.value = result.hits.map((hit) => ({ ...hit, source: 'curseforge' as const }))
      totalHits.value = result.totalHits
    } else {
      const result = await bridge.searchModrinth({
        projectType: active.value,
        query: search.value,
        gameVersion: gameVersion.value,
        loader: showLoader.value ? loader.value : '',
        category: active.value === 'mod' && type.value !== 'all' ? type.value : '',
        limit: 24,
      })
      hits.value = result.hits.map((hit) => ({ ...hit, source: 'modrinth' as const }))
      totalHits.value = result.totalHits
      void loadTranslations(hits.value)
    }
    searchCache.set(cacheKey, {
      at: Date.now(),
      hits: hits.value,
      totalHits: totalHits.value,
    })
  } catch (error) {
    searchError.value = error instanceof Error ? error.message : String(error)
    hits.value = []
    totalHits.value = 0
  } finally {
    searching.value = false
  }
}

function resetSearch(): void {
  search.value = ''
  gameVersion.value = ''
  source.value = 'modrinth'
  type.value = 'all'
  loader.value = ''
  void runSearch()
}

function openInstall(hit: InstallProject): void {
  installProject.value = hit
  installKind.value = active.value
  installOpen.value = true
}

watch(active, (value) => {
  selectedVersion.value = null
  hits.value = []
  totalHits.value = 0
  searchError.value = ''
  hasSearched.value = false
  if (value !== 'vanilla') {
    void runSearch()
  }
})

onMounted(() => {
  if (typeof route.query.gameVersion === 'string') {
    gameVersion.value = route.query.gameVersion
  }
  if (typeof route.query.loader === 'string') {
    loader.value = route.query.loader
  }
  const tab = typeof route.query.tab === 'string' ? route.query.tab : ''
  if (categories.some((item) => item.id === tab)) {
    active.value = tab
  }
  void loadCatalog()
  void downloads.initialize()
})

const categoryTitle = computed(() => {
  if (isVanilla.value) return '原版游戏'
  return `${category.value.label}下载`
})

const categoryLead = computed(() => {
  if (isVanilla.value) return '从官方版本列表里挑一个世界，人家替你铺好行囊。'
  if (active.value === 'mod') return '在 Modrinth 的官方接口里翻找，挑一个适合当前世界的版本。'
  if (active.value === 'modpack') return '把一整套世界收进来，不用自己一件件挑。'
  if (active.value === 'datapack') return '会放进最近打开过的存档；数据包只留在本地。'
  if (active.value === 'resourcepack') return '让世界的材质多一点颜色，先看看它和版本合不合拍。'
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
        <div class="download-head-actions">
          <FluentButton variant="secondary" size="sm" @click="router.push('/downloads')">
            <FluentIcon icon="arrow-download-20-regular" :width="15" />
            下载列表
            <span v-if="downloads.activeTasks.length" class="download-head-badge">
              {{ downloads.activeTasks.length }}
            </span>
          </FluentButton>
          <span class="rl-chip accent">官方源</span>
        </div>
      </header>

      <div class="install-target">
        <FluentIcon icon="folder-20-regular" :width="14" />
        <span>安装到：{{ gameDirLabel }}</span>
        <FluentButton variant="subtle" size="sm" @click="router.push('/settings')">去设置</FluentButton>
      </div>

      <FluentInfoBar
        v-if="isVanilla && catalogError"
        severity="error"
        title="官方列表没有回来"
        :message="catalogError"
        :closable="false"
      />
      <div v-if="isVanilla && catalogError" class="catalog-retry">
        <FluentButton variant="secondary" size="sm" @click="loadCatalog">
          再试一次
        </FluentButton>
      </div>

      <button
        v-if="downloads.activeTasks.length"
        type="button"
        class="download-list-banner"
        @click="router.push('/downloads')"
      >
        <span class="banner-dot" />
        <span>人家正在铺 {{ downloads.activeTasks.length }} 份行囊</span>
        <strong>查看下载列表 →</strong>
      </button>

      <Transition name="category-swap" mode="out-in">
        <div :key="active" class="category-body">
      <template v-if="isVanilla">
        <FluentCard v-if="selectedVersion" class="download-panel install-panel">
          <div class="install-head">
            <FluentButton variant="subtle" size="sm" @click="backToVersions">
              <FluentIcon icon="arrow-left-20-regular" :width="15" />
              返回版本列表
            </FluentButton>
            <div class="install-version-copy">
              <span class="panel-kicker">准备安装</span>
              <h2>{{ selectedVersion.id }}</h2>
              <p>
                {{ versionKindLabel(selectedVersion.kind) }} ·
                {{ formatDateTime(selectedVersion.releaseTime) }}
              </p>
            </div>
          </div>

          <div class="loader-title">选择加载器</div>
          <div class="loader-grid">
            <button
              v-for="loader in installLoaderOptions"
              :key="loader.id"
              type="button"
              class="loader-card"
              :class="{ selected: selectedLoader === loader.id }"
              @click="selectedLoader = loader.id"
            >
              <FluentIcon :icon="loader.icon" :width="20" />
              <strong>{{ loader.label }}</strong>
              <span>{{ loader.description }}</span>
              <FluentIcon
                v-if="selectedLoader === loader.id"
                icon="checkmark-circle-20-regular"
                :width="15"
                class="loader-check"
              />
            </button>
          </div>

          <div v-if="supportsLoaderVersion" class="loader-version-row">
            <div class="loader-version-label">
              <span>加载器版本</span>
              <small>
                {{
                  loaderVersionsLoading
                    ? '人家正在问官方源……'
                    : loaderVersionError || '挑一个要装的版本，默认最新。'
                }}
              </small>
            </div>
            <FluentComboBox
              v-model="loaderVersion"
              :items="loaderVersionItems"
              :disabled="loaderVersionsLoading || !loaderVersionItems.length"
              placeholder="选择加载器版本"
              class="loader-version-select"
            />
          </div>

          <div v-if="selectedLoader === 'optifine'" class="optifine-picker">
            <div class="loader-version-label">
              <span>OptiFine 安装器</span>
              <small>从 OptiFine 官网下载的安装器，启动器不内置、不分发。</small>
            </div>
            <div class="inline-control">
              <FluentTextBox
                v-model="optifineInstaller"
                placeholder="OptiFine_xxx.jar 的本地路径"
                clearable
                class="grow"
              />
              <FluentButton variant="secondary" size="sm" @click="pickOptifineInstaller">
                <FluentIcon icon="folder-20-regular" :width="14" />
                选择安装器
              </FluentButton>
            </div>
            <p v-if="optifinePickError" class="loader-version-error">{{ optifinePickError }}</p>
          </div>

          <div class="install-action-bar">
            <span>安装到：{{ gameDirLabel }}</span>
            <FluentButton
              variant="primary"
              :disabled="installDisabled"
              @click="installSelected"
            >
              <FluentIcon
                :icon="selectedLoader === 'optifine' ? 'play-20-regular' : 'arrow-download-20-regular'"
                :width="15"
              />
              {{ selectedLoader === 'optifine' ? '运行安装器' : '开始下载' }}
            </FluentButton>
          </div>
        </FluentCard>

        <template v-else>
          <FluentCard v-if="latestRelease || latestSnapshot" class="download-panel latest-panel">
            <div class="panel-head compact">
              <div>
                <div class="panel-kicker">最新版本</div>
                <h2>从官方列表里挑一个</h2>
              </div>
              <FluentIcon icon="globe-20-regular" :width="20" class="panel-icon" />
            </div>

            <button
              v-if="latestRelease"
              type="button"
              class="latest-row"
              @click="selectVersion(latestRelease)"
            >
              <span class="latest-icon"><FluentIcon icon="globe-20-regular" :width="21" /></span>
              <span class="latest-copy">
                <strong>{{ latestRelease.id }}</strong>
                <span>最新正式版 · {{ formatDateTime(latestRelease.releaseTime) }}</span>
              </span>
              <FluentIcon icon="chevron-right-20-regular" :width="16" />
            </button>
            <button
              v-if="latestSnapshot"
              type="button"
              class="latest-row"
              @click="selectVersion(latestSnapshot)"
            >
              <span class="latest-icon snapshot"><FluentIcon icon="beaker-20-regular" :width="21" /></span>
              <span class="latest-copy">
                <strong>{{ latestSnapshot.id }}</strong>
                <span>最新预览版 · {{ formatDateTime(latestSnapshot.releaseTime) }}</span>
              </span>
              <FluentIcon icon="chevron-right-20-regular" :width="16" />
            </button>
          </FluentCard>

          <FluentCard v-if="catalogLoading && !catalog" class="download-panel latest-panel">
            <div class="version-skeleton">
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
              <button type="button" class="version-group-head" @click="toggleGroup(group.id)">
                <span>{{ group.label }}</span>
                <span class="version-count">{{ group.items.length }}</span>
                <FluentIcon
                  :icon="groupOpen(group.id) ? 'chevron-up-20-regular' : 'chevron-down-20-regular'"
                  :width="16"
                />
              </button>
              <Transition name="version-fold">
                <div v-if="groupOpen(group.id)" class="version-list">
                  <button
                    v-for="version in group.items"
                    :key="version.id"
                    type="button"
                    class="version-row"
                    @click="selectVersion(version)"
                  >
                    <span class="version-id">{{ version.id }}</span>
                    <span class="version-date">{{ formatDateTime(version.releaseTime) }}</span>
                    <FluentIcon icon="chevron-right-20-regular" :width="14" />
                  </button>
                </div>
              </Transition>
            </FluentCard>
          </div>

          <FluentCard
            v-if="!catalogLoading && !catalogError && !versionGroups.length"
            class="download-panel empty-panel"
          >
            <div class="empty-art">
              <FluentIcon icon="globe-20-regular" :width="28" />
            </div>
            <h2>官方列表暂时是空的</h2>
            <p>等一会儿再试一次，或者去「更多」看看别的东西。</p>
          </FluentCard>
        </template>
      </template>

      <template v-else>
        <FluentCard class="download-panel search-panel">
          <div class="search-grid">
            <label class="search-field">
              <span>名称</span>
              <FluentTextBox
                v-model="search"
                placeholder="例如：车万女仆 / Sodium"
                clearable
                @keyup.enter="runSearch"
              />
            </label>
            <label class="search-field">
              <span>来源</span>
              <FluentComboBox v-model="source" :items="sourceOptions" />
            </label>
            <label class="search-field">
              <span>版本</span>
              <FluentTextBox v-model="gameVersion" placeholder="全部（也可以自己填）" clearable />
            </label>
            <label v-if="showLoader" class="search-field">
              <span>加载器</span>
              <FluentComboBox v-model="loader" :items="loaderOptions" />
            </label>
            <label v-if="active === 'mod'" class="search-field">
              <span>类型</span>
              <FluentComboBox v-model="type" :items="typeOptions" />
            </label>
          </div>
          <div class="search-actions">
            <FluentButton
              variant="secondary"
              class="search-submit"
              :disabled="searching"
              @click="runSearch"
            >
              <FluentIcon icon="search-20-regular" :width="15" />
              {{ searching ? '正在找……' : '搜索' }}
            </FluentButton>
            <FluentButton variant="secondary" @click="resetSearch">重置条件</FluentButton>
            <span class="search-source">结果来自 Modrinth 官方接口</span>
          </div>
        </FluentCard>

        <FluentInfoBar
          v-if="searchError"
          severity="warning"
          title="这条路暂时有点雾"
          :message="searchError"
          :closable="false"
        />

        <div v-if="searching" class="result-skeleton">
          <FluentCard v-for="index in 3" :key="index" class="download-panel">
            <div class="skeleton-row">
              <span class="skeleton-block" />
              <div class="skeleton-copy">
                <span class="skeleton-line wide" />
                <span class="skeleton-line" />
              </div>
              <span class="skeleton-pill" />
            </div>
          </FluentCard>
        </div>

        <div v-else-if="hits.length" class="hit-results">
          <div class="results-head">
            <span>找到 {{ totalHits }} 个结果</span>
            <span class="results-source">{{ category.label }} · Modrinth</span>
          </div>
          <FluentCard v-for="hit in hits" :key="hit.projectId" class="download-panel hit-card">
            <div class="hit-row">
              <span class="hit-icon">
                <img v-if="hit.iconUrl" :src="hit.iconUrl" alt="" loading="lazy" />
                <FluentIcon v-else :icon="category.icon" :width="22" />
              </span>
              <div class="hit-copy">
                <div class="hit-title">
                  <strong>{{ hit.title }}</strong>
                  <span v-if="translations[hit.projectId]" class="hit-translated">中文简介</span>
                </div>
                <p>{{ translatedSummary(hit) }}</p>
                <p
                  v-if="
                    translations[hit.projectId] &&
                    translations[hit.projectId].translated &&
                    translations[hit.projectId].original
                  "
                  class="hit-original"
                >
                  {{ translations[hit.projectId].original }}
                </p>
                <div class="hit-meta">
                  <span>{{ formatCount(hit.downloads) }} 次下载</span>
                  <span v-if="hit.gameVersions.length">
                    {{ hit.gameVersions.slice(0, 3).join(' · ') }}
                  </span>
                  <span v-if="hit.loaders.length">{{ hit.loaders.slice(0, 3).join(' / ') }}</span>
                </div>
              </div>
              <FluentButton
                variant="primary"
                size="sm"
                :disabled="downloads.starting"
                @click="openInstall(hit)"
              >
                <FluentIcon icon="arrow-download-20-regular" :width="15" />
                安装
              </FluentButton>
            </div>
          </FluentCard>
        </div>

        <FluentCard v-else-if="hasSearched && !searchError" class="download-panel empty-panel">
          <div class="empty-art">
            <FluentIcon icon="search-20-regular" :width="28" />
          </div>
          <h2>这一圈没有捞到东西</h2>
          <p>换一个名字、版本或加载器再找找看？也许它藏在更深的水里。</p>
        </FluentCard>

        <FluentCard v-else class="download-panel empty-panel">
          <div class="empty-art">
            <FluentIcon :icon="category.icon" :width="28" />
          </div>
          <h2>想找点什么？</h2>
          <p>
            输入名字，或者直接空着条件按「搜索」，人家会把 {{ category.label }} 里最靠前的几页带回来。
          </p>
          <div class="empty-chips">
            <span class="rl-chip">Modrinth</span>
            <span class="rl-chip accent">官方源</span>
          </div>
        </FluentCard>
      </template>
        </div>
      </Transition>
    </div>

    <ModInstallDialog
      v-model:open="installOpen"
      :project="installProject"
      :kind="installKind"
    />
  </div>
</template>

<style scoped>
.download-shell {
  display: flex;
  height: 100%;
  min-height: 0;
  overflow: hidden;
}

.download-content {
  flex: 1;
  min-width: 0;
  min-height: 0;
  overflow-x: hidden;
  overflow-y: auto;
  padding: 26px 30px 38px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.download-content > * {
  flex-shrink: 0;
}

.category-body {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.category-swap-enter-active,
.category-swap-leave-active {
  transition: transform 0.22s cubic-bezier(0.22, 1, 0.36, 1);
}

.category-swap-enter-from {
  transform: translateY(8px);
}

.category-swap-leave-to {
  transform: translateY(-5px);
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

.download-head-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}

.download-head-badge {
  min-width: 16px;
  height: 16px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0 4px;
  border-radius: 999px;
  background: var(--accent);
  color: #fff;
  font-size: 9px;
  font-weight: 700;
}

.download-list-banner {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  padding: 9px 13px;
  border: 1px solid color-mix(in srgb, var(--accent) 18%, var(--border-subtle));
  border-radius: 10px;
  background: color-mix(in srgb, var(--accent) 4%, transparent);
  color: var(--text-secondary);
  font-size: 10.5px;
  text-align: left;
  cursor: pointer;
}

.download-list-banner:hover {
  background: var(--bg-hover);
}

.download-list-banner strong {
  margin-left: auto;
  color: var(--accent);
  font-weight: 600;
}

.banner-dot {
  width: 7px;
  height: 7px;
  flex-shrink: 0;
  border-radius: 999px;
  background: var(--accent);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 12%, transparent);
  animation: banner-pulse 1.6s ease-in-out infinite;
}

@keyframes banner-pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.45; }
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

.latest-row {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 8px;
  border: 0;
  border-radius: 10px;
  background: transparent;
  text-align: left;
  cursor: pointer;
}

.latest-row:hover {
  background: var(--bg-hover);
}

.latest-icon {
  width: 38px;
  height: 38px;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 10px;
  background: var(--rl-accent-soft);
  color: var(--accent);
}

.latest-icon.snapshot {
  background: color-mix(in srgb, var(--accent) 7%, #f1e9ff);
  color: color-mix(in srgb, var(--accent) 60%, #7c5bd6);
}

.latest-copy {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.latest-copy strong {
  color: var(--text-primary);
  font-size: 14px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.latest-copy span {
  color: var(--text-muted);
  font-size: 10.5px;
}

.install-head {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 8px;
}

.install-version-copy {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.install-version-copy h2 {
  margin: 0;
  color: var(--text-primary);
  font-size: 24px;
}

.install-version-copy p {
  color: var(--text-muted);
  font-size: 10.5px;
}

.loader-title {
  margin-top: 20px;
  color: var(--text-secondary);
  font-size: 11px;
  font-weight: 650;
}

.loader-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
  margin-top: 9px;
}

.loader-card {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 3px;
  padding: 12px;
  border: 1px solid var(--border-subtle);
  border-radius: 10px;
  background: color-mix(in srgb, var(--bg-card-solid) 52%, transparent);
  color: var(--text-muted);
  text-align: left;
  cursor: pointer;
}

.loader-card strong {
  margin-top: 3px;
  color: var(--text-primary);
  font-size: 12px;
}

.loader-card span {
  font-size: 9.5px;
  line-height: 1.5;
}

.loader-card.selected {
  border-color: color-mix(in srgb, var(--accent) 32%, var(--border-subtle));
  background: var(--rl-accent-soft);
  color: var(--accent);
}

.loader-check {
  position: absolute;
  top: 9px;
  right: 9px;
  color: var(--accent);
}

.loader-card.disabled {
  opacity: 0.48;
  cursor: default;
}

.install-action-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  margin-top: 22px;
  padding-top: 14px;
  border-top: 1px solid var(--border-subtle);
}

.loader-version-row,
.optifine-picker {
  display: flex;
  align-items: center;
  gap: 14px;
  margin-top: 14px;
  padding: 12px;
  border: 1px solid var(--border-subtle);
  border-radius: 10px;
  background: color-mix(in srgb, var(--bg-card-solid) 56%, transparent);
}

.loader-version-label {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.loader-version-label > span {
  color: var(--text-primary);
  font-size: 11.5px;
  font-weight: 600;
}

.loader-version-label small {
  color: var(--text-muted);
  font-size: 9.5px;
  line-height: 1.5;
}

.loader-version-select {
  flex: 0 1 250px;
  min-width: 0;
}

.optifine-picker {
  flex-direction: column;
  align-items: stretch;
  gap: 9px;
}

.optifine-picker .inline-control {
  display: flex;
  align-items: center;
  gap: 8px;
}

.optifine-picker .grow {
  flex: 1;
  min-width: 0;
}

.loader-version-error {
  margin: 0;
  color: #c42b1c;
  font-size: 10px;
}

.install-action-bar > span {
  color: var(--text-muted);
  font-size: 10.5px;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.install-action-bar .fluent-button {
  flex-shrink: 0;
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
  max-height: 420px;
  margin-top: 10px;
  overflow-y: auto;
  overflow-x: hidden;
}

.version-fold-enter-active,
.version-fold-leave-active {
  transition:
    max-height 0.28s cubic-bezier(0.22, 1, 0.36, 1),
    opacity 0.2s ease;
  overflow: hidden;
}

.version-fold-enter-from,
.version-fold-leave-to {
  max-height: 0;
  opacity: 0;
}

.version-fold-enter-to,
.version-fold-leave-from {
  max-height: 420px;
  opacity: 1;
}

.version-row {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 7px 8px;
  border: 0;
  border-radius: 7px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 11.5px;
  text-align: left;
  cursor: pointer;
}

.version-row:hover {
  background: var(--bg-hover);
}

.version-row:nth-child(odd) {
  background: color-mix(in srgb, var(--bg-card-solid) 68%, transparent);
}

.version-id {
  flex: 1;
  min-width: 0;
  font-weight: 550;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.version-date {
  color: var(--text-muted);
  font-size: 10.5px;
  white-space: nowrap;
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
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--text-primary);
  font-size: 12.5px;
  font-weight: 600;
  text-align: left;
  cursor: pointer;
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
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px 28px;
  align-items: center;
}

.search-field {
  display: grid;
  grid-template-columns: 58px minmax(0, 1fr);
  align-items: center;
  gap: 10px;
  min-width: 0;
}

.search-field :deep(.fluent-text-box),
.search-field :deep(.fluent-select-wrapper),
.search-field :deep(.fluent-select),
.search-field :deep(.fluent-combo-box),
.search-field :deep(.combo-box-container),
.search-field :deep(.combo-box-field) {
  width: 100%;
  min-width: 0;
}

.search-field :deep(.text-box-input) {
  width: 100%;
  min-width: 0;
}

.search-field > span {
  color: var(--text-secondary);
  font-size: 11px;
  font-weight: 600;
  white-space: nowrap;
}

.search-submit {
  color: var(--accent);
  border-color: color-mix(in srgb, var(--accent) 34%, var(--border-strong));
}

.search-actions {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
  margin-top: 14px;
}

.search-source {
  margin-left: auto;
  color: var(--text-muted);
  font-size: 10px;
}

.result-skeleton {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.hit-results {
  display: flex;
  flex-direction: column;
  gap: 9px;
}

.results-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  color: var(--text-secondary);
  font-size: 11px;
  font-weight: 600;
}

.results-source {
  color: var(--text-muted);
  font-size: 10px;
  font-weight: 500;
}

.hit-card {
  padding: 14px 16px;
}

.hit-row {
  display: flex;
  align-items: flex-start;
  gap: 13px;
  min-width: 0;
}

.hit-icon {
  width: 46px;
  height: 46px;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border-radius: 11px;
  background: var(--rl-accent-soft);
  color: var(--accent);
}

.hit-icon img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.hit-copy {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.hit-title {
  display: flex;
  align-items: baseline;
  gap: 8px;
  min-width: 0;
}

.hit-title strong {
  color: var(--text-primary);
  font-size: 13.5px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.hit-version {
  color: var(--accent);
  font-size: 9.5px;
  white-space: nowrap;
}

.hit-translated {
  flex-shrink: 0;
  padding: 1px 5px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--accent) 9%, transparent);
  color: var(--accent);
  font-size: 8.5px;
}

.hit-original {
  color: var(--text-muted);
  font-size: 9px;
  line-height: 1.5;
  opacity: 0.72;
  display: -webkit-box;
  -webkit-line-clamp: 1;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.hit-copy p {
  color: var(--text-muted);
  font-size: 10.5px;
  line-height: 1.55;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.hit-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 12px;
  color: var(--text-muted);
  font-size: 9.5px;
}

.hit-row > .fluent-button {
  flex-shrink: 0;
  margin-top: 2px;
}

@media (max-width: 780px) {
  .hit-row {
    flex-wrap: wrap;
  }

  .hit-row > .fluent-button {
    width: 100%;
    justify-content: center;
  }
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

