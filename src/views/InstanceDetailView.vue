<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { convertFileSrc } from '@tauri-apps/api/core'
import { Menu, MenuItem } from '@tauri-apps/api/menu'
import ModInstallDialog from '@/components/ModInstallDialog.vue'
import ModLookupDialog from '@/components/ModLookupDialog.vue'
import {
  FluentButton,
  FluentCard,
  FluentComboBox,
  FluentEmptyState,
  FluentIcon,
  FluentInfoBar,
  FluentSettingsCard,
  FluentSlider,
  FluentTextBox,
  FluentToggleSwitch,
} from 'vue-fluent-widgets'
import SegmentedControl from '@/components/SegmentedControl.vue'
import { bridge, isTauri } from '@/lib/bridge'
import { useAppStore } from '@/stores/app'
import { useSettingsStore } from '@/stores/settings'
import { useTasksStore } from '@/stores/tasks'
import type {
  ExportResult,
  InstanceSettings,
  ModIssue,
  InstallProject,
  ResourceEntry,
} from '@/types'

const app = useAppStore()
const settings = useSettingsStore()
const tasks = useTasksStore()
const route = useRoute()
const router = useRouter()

const tabValues = ['overview', 'setup', 'mod', 'resourcepack', 'shaderpack', 'save']
const initialTab =
  typeof route.query.tab === 'string' && tabValues.includes(route.query.tab)
    ? route.query.tab
    : 'overview'
const tab = ref(initialTab)
const resources = ref<ResourceEntry[]>([])
const loadingResources = ref(false)
const resourceError = ref('')
const modDialogOpen = ref(false)
const modDialogProject = ref<InstallProject | null>(null)
const modLookupOpen = ref(false)
const modLookupTarget = ref<ResourceEntry | null>(null)
const modMenu = ref<{ item: ResourceEntry; x: number; y: number } | null>(null)
let nativeModMenu: Menu | null = null
const modFilter = ref<'all' | 'enabled' | 'disabled' | 'updatable'>('all')
const modSearch = ref('')
const updatablePaths = ref<string[]>([])
const checkingUpdates = ref(false)
const updateProgress = ref({ done: 0, total: 0 })
const modIssues = ref<ModIssue[]>([])
const modIssuesLoading = ref(false)
const togglingPath = ref('')
const selectedPaths = ref<string[]>([])
const batchBusy = ref(false)
const deleteArmed = ref(false)
let deleteTimer: number | undefined

const setup = ref<InstanceSettings>({
  javaMode: 'auto',
  javaPath: '',
  memoryMode: 'global',
  memoryMb: null,
  memoryOptimize: false,
  gcMode: 'auto',
  jvmArgs: '',
  gameArgs: '',
  preLaunchCommand: '',
  serverLogin: 'inherit',
  disableLwjglUnsafe: false,
  useHighPerformanceGpu: false,
})
const setupReady = ref(false)
const setupSaving = ref(false)
const setupMessage = ref('')
const isolationBusy = ref(false)
const isolationMessage = ref('')
let setupTimer: number | undefined

const exporting = ref(false)
const exportResult = ref<ExportResult | null>(null)
const exportError = ref('')

const selectableResources = computed(() =>
  visibleResources.value.filter((item) => item.kind !== 'save'),
)
const allSelected = computed(
  () =>
    selectableResources.value.length > 0 &&
    selectedPaths.value.length === selectableResources.value.length,
)

const visibleResources = computed(() => {
  if (tab.value !== 'mod') return resources.value
  let mods = resources.value.filter((item) => item.kind === 'mod')
  if (modFilter.value === 'enabled') mods = mods.filter((item) => item.enabled)
  if (modFilter.value === 'disabled') mods = mods.filter((item) => !item.enabled)
  if (modFilter.value === 'updatable') {
    mods = mods.filter((item) => updatablePaths.value.includes(item.path))
  }
  const term = modSearch.value.trim().toLowerCase()
  if (term) {
    mods = mods.filter((item) =>
      [item.name, item.modId ?? '', item.path, item.description]
        .join(' ')
        .toLowerCase()
        .includes(term),
    )
  }
  return mods
})

const modFilterModel = computed({
  get: () => modFilter.value,
  set: (value: string) => {
    modFilter.value = value as typeof modFilter.value
  },
})

const modFilterOptions = computed(() => {
  const mods = resources.value.filter((item) => item.kind === 'mod')
  return [
    { label: `全部 ${mods.length}`, value: 'all' },
    { label: `已启用 ${mods.filter((item) => item.enabled).length}`, value: 'enabled' },
    { label: `已禁用 ${mods.filter((item) => !item.enabled).length}`, value: 'disabled' },
    { label: `可更新 ${updatablePaths.value.length}`, value: 'updatable' },
  ]
})

const tabs = [
  { label: '概览', value: 'overview' },
  { label: '设置', value: 'setup' },
  { label: '模组', value: 'mod' },
  { label: '资源包', value: 'resourcepack' },
  { label: '光影', value: 'shaderpack' },
  { label: '存档', value: 'save' },
]

const instance = computed(() => {
  const id = String(route.params.id ?? '')
  return app.instances.find((item) => item.id === id) ?? null
})

const activeTabLabel = computed(
  () => tabs.find((item) => item.value === tab.value)?.label ?? '概览',
)

const javaModeOptions = [
  { label: '跟着习惯', value: 'auto' },
  { label: '单独挑一把', value: 'custom' },
]

const memoryModeOptions = [
  { label: '跟随全局', value: 'global' },
  { label: '自动分配', value: 'auto' },
  { label: '手动指定', value: 'custom' },
]

const gcModeOptions = [
  { label: '跟着 Java 走', value: 'auto' },
  { label: '标准 G1GC', value: 'g1' },
  { label: '调优 G1GC', value: 'g1_tuned' },
  { label: '尽量用 ZGC', value: 'zgc' },
  { label: '分代 ZGC（Java 21+）', value: 'zgc_gen' },
  { label: '不指定', value: 'none' },
]

const serverLoginOptions = [
  { label: '跟随账号', value: 'inherit' },
  { label: '正版', value: 'online' },
  { label: '离线', value: 'offline' },
]

const javaMode = computed({
  get: () => setup.value.javaMode,
  set: (value: string) => {
    setup.value.javaMode = value as 'auto' | 'custom'
  },
})

const javaOptions = computed(() => [
  { label: '跟着「习惯」里的 Java', value: '' },
  ...app.javaList.map((java) => ({
    label: `Java ${java.major} · ${java.vendor}`,
    value: java.path,
  })),
])

const setupMemory = computed({
  get: () => setup.value.memoryMb ?? settings.memoryMb,
  set: (value: number) => {
    setup.value.memoryMb = value
  },
})

const memoryMode = computed({
  get: () => setup.value.memoryMode,
  set: (value: string) => {
    setup.value.memoryMode = value as InstanceSettings['memoryMode']
    if (value === 'custom' && !setup.value.memoryMb) {
      setup.value.memoryMb = settings.memoryMb
    }
  },
})

const memorySummary = computed(() => {
  if (setup.value.memoryMode === 'auto') return '启动前按当前可用内存重新计算，不写死。'
  if (setup.value.memoryMode === 'custom') {
    return `只给这个世界 ${Math.round(setupMemory.value / 1024)} GB。`
  }
  const global = settings.memoryAuto
    ? '自动分配'
    : `${Math.round(settings.memoryMb / 1024)} GB`
  return `跟随「习惯」里的内存设置（${global}）。`
})

const isolationEnabled = computed({
  get: () => Boolean(instance.value?.isolated),
  set: (value: boolean) => {
    void changeIsolation(value)
  },
})

async function changeIsolation(enabled: boolean): Promise<void> {
  const current = instance.value
  if (!current || isolationBusy.value) return
  isolationBusy.value = true
  isolationMessage.value = ''
  try {
    const result = await bridge.setInstanceIsolation(
      current.gameDir,
      current.id,
      enabled,
    )
    isolationMessage.value = result.message
    await app.refreshInstances()
  } catch (error) {
    isolationMessage.value = error instanceof Error ? error.message : String(error)
  } finally {
    isolationBusy.value = false
  }
}

async function loadSetup(): Promise<void> {
  if (!instance.value) return
  setupReady.value = false
  try {
    setup.value = await bridge.loadInstanceSettings(instance.value.gameDir, instance.value.id)
  } catch {
    setup.value = {
      javaMode: 'auto',
      javaPath: '',
      memoryMode: 'global',
      memoryMb: null,
      memoryOptimize: false,
      gcMode: 'auto',
      jvmArgs: '',
      gameArgs: '',
      preLaunchCommand: '',
      serverLogin: 'inherit',
      disableLwjglUnsafe: false,
      useHighPerformanceGpu: false,
    }
  }
  setupReady.value = true
}

async function persistSetup(): Promise<void> {
  if (!instance.value || !setupReady.value || setupSaving.value) return
  setupSaving.value = true
  try {
    await bridge.saveInstanceSettings(instance.value.gameDir, instance.value.id, {
      ...setup.value,
    })
    setupMessage.value = '已经收好了'
    window.setTimeout(() => {
      setupMessage.value = ''
    }, 1800)
  } catch {
    setupMessage.value = '预览里只记在页面上……'
  } finally {
    setupSaving.value = false
  }
}

async function exportMrpack(): Promise<void> {
  if (!instance.value || exporting.value) return
  const target = instance.value
  const task = tasks.create(
    '把这个世界收成 Modrinth 整合包',
    '只放 overrides 和索引，不塞游戏本体',
    ['整理文件', '写入 mrpack', '收尾'],
  )
  tasks.setStep(task.id, 0, 'running')
  exporting.value = true
  exportError.value = ''
  exportResult.value = null
  try {
    const result = await bridge.exportMrpack(target.gameDir, target.id)
    exportResult.value = result
    tasks.setStep(task.id, 0, 'done')
    tasks.setStep(task.id, 1, 'done')
    tasks.setStep(task.id, 2, 'done')
    tasks.complete(task.id)
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    exportError.value = message
    tasks.fail(task.id, message)
  } finally {
    exporting.value = false
  }
}

async function exportInstance(): Promise<void> {
  if (!instance.value || exporting.value) return
  const target = instance.value
  const task = tasks.create(
    '把这个世界的行囊收成整合包',
    '只打包本地文件，不会下载任何东西',
    ['整理文件', '写入压缩包', '收尾'],
  )
  tasks.setStep(task.id, 0, 'running')
  exporting.value = true
  exportError.value = ''
  exportResult.value = null
  try {
    const result = await bridge.exportInstance(target.gameDir, target.id)
    exportResult.value = result
    tasks.setStep(task.id, 0, 'done')
    tasks.setStep(task.id, 1, 'done')
    tasks.setStep(task.id, 2, 'done')
    tasks.complete(task.id)
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    exportError.value = message
    tasks.fail(task.id, message)
  } finally {
    exporting.value = false
  }
}

watch(
  setup,
  () => {
    if (!setupReady.value) return
    if (setupTimer) window.clearTimeout(setupTimer)
    setupTimer = window.setTimeout(() => {
      void persistSetup()
    }, 360)
  },
  { deep: true },
)

async function loadResources(kind: string): Promise<void> {
  if (!instance.value || kind === 'overview' || kind === 'setup') return
  loadingResources.value = true
  resourceError.value = ''
  selectedPaths.value = []
  deleteArmed.value = false
  updatablePaths.value = []
  if (kind !== 'mod') {
    modIssues.value = []
  }
  try {
    resources.value = await bridge.scanInstanceResources(
      instance.value.contentDir || instance.value.gameDir,
      kind as ResourceEntry['kind'],
    )
    if (kind === 'mod') {
      modIssuesLoading.value = true
      try {
        modIssues.value = await bridge.analyzeMods(
          instance.value.contentDir || instance.value.gameDir,
        )
      } catch {
        modIssues.value = []
      } finally {
        modIssuesLoading.value = false
      }
    }
  } catch (error) {
    resourceError.value = error instanceof Error ? error.message : String(error)
    resources.value = []
    modIssues.value = []
  } finally {
    loadingResources.value = false
  }
}

watch(
  [tab, instance],
  () => {
    if (tab.value === 'setup') {
      void loadSetup()
      return
    }
    void loadResources(tab.value)
  },
  { immediate: true },
)

watch(tab, (value) => {
  modFilter.value = 'all'
  modSearch.value = ''
  selectedPaths.value = []
  const nextQuery = value === 'overview' ? {} : { tab: value }
  if (String(route.query.tab ?? '') !== String(nextQuery.tab ?? '')) {
    void router.replace({ query: nextQuery })
  }
})

watch(modFilter, () => {
  selectedPaths.value = []
})

function formatBytes(bytes: number): string {
  if (!bytes) return '0 B'
  const units = ['B', 'KB', 'MB', 'GB']
  const index = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1)
  return `${(bytes / 1024 ** index).toFixed(index === 0 ? 0 : 1)} ${units[index]}`
}

function relativeTime(seconds: number): string {
  if (!seconds) return '还没有启动记录'
  const diff = Math.max(0, Date.now() / 1000 - seconds)
  if (diff < 60) return '刚刚'
  if (diff < 3600) return `${Math.floor(diff / 60)} 分钟前`
  if (diff < 86400) return `${Math.floor(diff / 3600)} 小时前`
  return `${Math.floor(diff / 86400)} 天前`
}

function resourceIcon(icon?: string): string {
  if (!icon) return ''
  if (/^(data:|https?:|asset:|blob:)/i.test(icon)) return icon
  return isTauri() ? convertFileSrc(icon) : icon
}

function reveal(): void {
  if (instance.value) {
    void bridge.revealPath(instance.value.contentDir || instance.value.gameDir)
  }
}

function downloadMods(): void {
  if (!instance.value) return
  void router.push({
    path: '/download',
    query: {
      tab: 'mod',
      gameVersion: instance.value.version,
      loader: instance.value.loader.toLowerCase(),
    },
  })
}

async function openModMenu(item: ResourceEntry, event: MouseEvent): Promise<void> {
  if (item.kind !== 'mod') return
  event.preventDefault()
  if (isTauri()) {
    try {
      const details = await MenuItem.new({
        text: '详情 / 更新',
        action: () => openModDetails(item),
      })
      const toggle = await MenuItem.new({
        text: item.enabled ? '临时禁用 Mod' : '重新启用',
        action: () => {
          void toggleResource(item)
        },
      })
      const menu = await Menu.new({ items: [details, toggle] })
      void nativeModMenu?.close()
      nativeModMenu = menu
      await menu.popup()
      return
    } catch {
      // Fall back to the in-window menu if the native menu cannot open.
    }
  }
  modMenu.value = { item, x: event.clientX, y: event.clientY }
}

function closeModMenu(): void {
  modMenu.value = null
}

function openModDetails(item: ResourceEntry): void {
  const current = instance.value
  if (!current || item.kind !== 'mod') return
  closeModMenu()
  resourceError.value = ''
  app.setActiveInstance(current.id)
  modLookupTarget.value = item
  modLookupOpen.value = true
}

function selectLookupProject(project: InstallProject): void {
  modDialogProject.value = project
  modDialogOpen.value = true
}

function normalizeVersion(value?: string): string {
  return (value || '').toLowerCase().replace(/[^a-z0-9]/g, '')
}

function isNewerVersion(local: string | null | undefined, latest: string): boolean {
  const left = normalizeVersion(local ?? '')
  const right = normalizeVersion(latest)
  if (!left || !right || left === right) return false
  if (right.includes(left) || left.includes(right)) return false
  return true
}

async function checkUpdates(): Promise<void> {
  const current = instance.value
  if (!current || checkingUpdates.value) return
  checkingUpdates.value = true
  updatablePaths.value = []
  try {
    const mods = resources.value.filter((item) => item.kind === 'mod')
    updateProgress.value = { done: 0, total: mods.length }
    let cursor = 0
    const workers = Array.from(
      { length: Math.min(4, Math.max(1, mods.length)) },
      async () => {
        while (cursor < mods.length) {
          const mod = mods[cursor]
          cursor += 1
          try {
            const result = await bridge.searchModrinth({
              projectType: 'mod',
              query: mod.modId || mod.name,
              gameVersion: current.version,
              loader: current.loader.toLowerCase(),
              category: '',
              limit: 3,
            })
            const needle = (mod.modId || mod.name).toLowerCase()
            const hit =
              result.hits.find((candidate) => candidate.slug.toLowerCase() === needle) ??
              result.hits[0]
            if (hit) {
              const versions = await bridge.fetchModrinthVersions(hit.projectId)
              const preferred =
                versions.find(
                  (version) =>
                    version.gameVersions.includes(current.version) &&
                    version.loaders.some(
                      (loader) =>
                        loader.toLowerCase() === current.loader.toLowerCase(),
                    ),
                ) ?? versions[0]
              if (preferred && isNewerVersion(mod.version, preferred.versionNumber)) {
                updatablePaths.value.push(mod.path)
              }
            }
          } catch {
            // One unreadable mod should not stop the rest of the checks.
          } finally {
            updateProgress.value = {
              done: updateProgress.value.done + 1,
              total: mods.length,
            }
          }
        }
      },
    )
    await Promise.all(workers)
  } finally {
    checkingUpdates.value = false
  }
}

async function toggleResource(item: ResourceEntry): Promise<void> {
  if (item.kind === 'save' || togglingPath.value) return
  const gameDir = instance.value?.contentDir || instance.value?.gameDir
  if (!gameDir) return
  togglingPath.value = item.path
  resourceError.value = ''
  try {
    if (!isTauri()) {
      item.enabled = !item.enabled
      return
    }
    const updated = await bridge.setResourceEnabled(gameDir, item.path, !item.enabled)
    const index = resources.value.findIndex((entry) => entry.path === item.path)
    if (index >= 0) {
      resources.value[index] = updated
    }
    selectedPaths.value = selectedPaths.value.filter((path) => path !== item.path)
  } catch (error) {
    resourceError.value = error instanceof Error ? error.message : String(error)
  } finally {
    togglingPath.value = ''
  }
}

function isSelected(path: string): boolean {
  return selectedPaths.value.includes(path)
}

function toggleSelect(path: string): void {
  const index = selectedPaths.value.indexOf(path)
  if (index >= 0) {
    selectedPaths.value.splice(index, 1)
  } else {
    selectedPaths.value.push(path)
  }
  deleteArmed.value = false
}

function toggleSelectAll(): void {
  if (allSelected.value) {
    selectedPaths.value = []
  } else {
    selectedPaths.value = selectableResources.value.map((item) => item.path)
  }
  deleteArmed.value = false
}

function clearSelection(): void {
  selectedPaths.value = []
  deleteArmed.value = false
}

async function applyBatch(enabled: boolean): Promise<void> {
  if (!selectedPaths.value.length || batchBusy.value) return
  const gameDir = instance.value?.contentDir || instance.value?.gameDir
  if (!gameDir) return
  const paths = [...selectedPaths.value]
  const task = tasks.create(
    enabled ? '把选中的东西放回来' : '把选中的东西收起来',
    `共 ${paths.length} 件`,
    ['准备', '逐件整理', '收尾'],
  )
  tasks.setStep(task.id, 0, 'done')
  tasks.setStep(task.id, 1, 'running')
  batchBusy.value = true
  resourceError.value = ''
  try {
    if (!isTauri()) {
      for (const item of resources.value) {
        if (paths.includes(item.path)) item.enabled = enabled
      }
      tasks.setStep(task.id, 1, 'done')
      tasks.setStep(task.id, 2, 'done')
      tasks.complete(task.id)
      clearSelection()
      return
    }
    for (const [index, path] of paths.entries()) {
      const item = resources.value.find((entry) => entry.path === path)
      if (!item) continue
      const updated = await bridge.setResourceEnabled(gameDir, path, enabled)
      const found = resources.value.findIndex((entry) => entry.path === path)
      if (found >= 0) {
        resources.value[found] = updated
      }
      tasks.setProgress(task.id, Math.round(((index + 1) / paths.length) * 100))
    }
    tasks.setStep(task.id, 1, 'done')
    tasks.setStep(task.id, 2, 'done')
    tasks.complete(task.id)
    clearSelection()
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    tasks.fail(task.id, message)
    resourceError.value = message
  } finally {
    batchBusy.value = false
  }
}

async function deleteBatch(): Promise<void> {
  if (!selectedPaths.value.length || batchBusy.value) return
  if (!deleteArmed.value) {
    deleteArmed.value = true
    if (deleteTimer) window.clearTimeout(deleteTimer)
    deleteTimer = window.setTimeout(() => {
      deleteArmed.value = false
    }, 3200)
    return
  }

  const paths = [...selectedPaths.value]
  const gameDir = instance.value?.contentDir || instance.value?.gameDir
  if (!gameDir) return
  const task = tasks.create(
    '把选中的东西放进回收站',
    `共 ${paths.length} 件`,
    ['准备', '放进回收站', '刷新'],
  )
  tasks.setStep(task.id, 0, 'running')
  batchBusy.value = true
  resourceError.value = ''
  try {
    if (isTauri()) {
      await bridge.deleteResources(gameDir, paths)
    }
    tasks.setStep(task.id, 0, 'done')
    tasks.setStep(task.id, 1, 'done')
    tasks.setStep(task.id, 2, 'done')
    tasks.complete(task.id)
    resources.value = resources.value.filter((item) => !paths.includes(item.path))
    clearSelection()
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    tasks.fail(task.id, message)
    resourceError.value = message
  } finally {
    batchBusy.value = false
    deleteArmed.value = false
  }
}

function launch(): void {
  app.setActiveInstance(instance.value?.id ?? '')
  void app.launchActive()
}
</script>

<template>
  <div class="page page-narrow">
    <div class="detail-back">
      <FluentButton variant="subtle" size="sm" @click="router.push('/instances')">
        <FluentIcon icon="arrow-left-16-regular" :width="15" />
        回到世界列表
      </FluentButton>
    </div>

    <template v-if="instance">
      <header class="detail-hero rl-card">
        <div class="detail-icon">
          <FluentIcon icon="layer-20-regular" :width="30" />
        </div>
        <div class="detail-copy">
          <div class="detail-kicker">属于你的世界</div>
          <h1>{{ instance.name }}</h1>
          <div class="detail-chips">
            <span class="rl-chip accent">{{ instance.loader }}</span>
            <span class="rl-chip">{{ instance.version }}</span>
            <span class="rl-chip">Java {{ instance.javaVersion }}+</span>
            <span class="rl-chip">{{ instance.modCount }} 个模组</span>
            <span class="rl-chip">{{ instance.saveCount }} 个存档</span>
          </div>
        </div>
        <div class="detail-actions">
          <FluentButton variant="secondary" @click="downloadMods">
            <FluentIcon icon="arrow-download-20-regular" :width="16" />
            下载 Mod
          </FluentButton>
          <FluentButton variant="secondary" @click="reveal">
            <FluentIcon icon="folder-20-regular" :width="16" />
            去看看
          </FluentButton>
          <FluentButton variant="primary" @click="launch">
            <FluentIcon icon="play-20-filled" :width="16" />
            出发吧
          </FluentButton>
        </div>
      </header>

      <div class="detail-tabs">
        <SegmentedControl v-model="tab" :items="tabs" aria-label="实例页面" />
      </div>

      <FluentInfoBar
        v-if="resourceError"
        severity="error"
        title="有几件东西没有读出来……"
        :message="resourceError"
        :closable="false"
        class="detail-alert"
      />

      <template v-if="tab === 'overview'">
        <div class="rl-grid two overview-grid">
          <FluentCard class="overview-card">
            <div class="overview-title">它住的地方</div>
            <div class="overview-rows">
              <div class="overview-row">
                <span>世界的位置</span>
                <strong class="rl-mono">{{ instance.contentDir || instance.gameDir }}</strong>
              </div>
              <div class="overview-row">
                <span>版本的小房间</span>
                <strong class="rl-mono">{{ instance.versionDir }}</strong>
              </div>
              <div class="overview-row">
                <span>资源索引</span>
                <strong>{{ instance.hasAssets ? '已经准备好了' : '还缺一页' }}</strong>
              </div>
              <div class="overview-row">
                <span>上次有人来过</span>
                <strong>{{ relativeTime(instance.lastLaunched) }}</strong>
              </div>
            </div>
          </FluentCard>

          <FluentCard class="overview-card">
            <div class="overview-title">它收藏的东西</div>
            <div class="content-stats">
              <div class="content-stat">
                <strong>{{ instance.modCount }}</strong>
                <span>模组</span>
              </div>
              <div class="content-stat">
                <strong>{{ instance.resourcePackCount }}</strong>
                <span>资源包</span>
              </div>
              <div class="content-stat">
                <strong>{{ instance.shaderPackCount }}</strong>
                <span>光影</span>
              </div>
              <div class="content-stat">
                <strong>{{ instance.saveCount }}</strong>
                <span>存档</span>
              </div>
            </div>
            <div class="overview-note">
              这些数字是人家从本地小抽屉里数出来的。涟漪不会悄悄替换、更新，也不会把它们送去别处。
            </div>
            <div class="overview-actions">
              <FluentButton variant="secondary" :disabled="exporting" @click="exportInstance">
                <FluentIcon icon="arrow-download-20-regular" :width="15" />
                {{ exporting ? '正在收好……' : '导出 zip' }}
              </FluentButton>
              <FluentButton variant="secondary" :disabled="exporting" @click="exportMrpack">
                <FluentIcon icon="arrow-download-20-regular" :width="15" />
                导出 .mrpack
              </FluentButton>
              <FluentButton
                v-if="exportResult && !exportResult.path.startsWith('（')"
                variant="subtle"
                size="sm"
                @click="bridge.revealPath(exportResult.path)"
              >
                <FluentIcon icon="folder-20-regular" :width="14" />
                去看看
              </FluentButton>
            </div>
            <div v-if="exportResult" class="export-note">
              已经收在 <span class="rl-mono">{{ exportResult.path }}</span>（{{ exportResult.files }} 个文件）
            </div>
            <div v-if="exportError" class="export-error">{{ exportError }}</div>
          </FluentCard>
        </div>
      </template>

      <template v-else-if="tab === 'setup'">
        <div class="setup-grid">
          <FluentSettingsCard
            title="Java 钥匙"
            description="这个世界的 Java 会覆盖「习惯」里的选择。"
            icon="code-20-regular"
          >
            <SegmentedControl v-model="javaMode" :items="javaModeOptions" aria-label="Java 模式" />
            <div v-if="setup.javaMode === 'custom'" class="setup-java-row">
              <FluentComboBox
                v-model="setup.javaPath"
                :items="javaOptions"
                placeholder="挑一个本机 Java"
                class="grow"
              />
              <FluentButton
                variant="subtle"
                size="sm"
                :disabled="app.javaLoading"
                title="重新找一遍本机 Java"
                @click="app.detectJava()"
              >
                <FluentIcon icon="arrow-clockwise-20-regular" :width="14" />
              </FluentButton>
            </div>
            <div v-else class="setup-note">会跟着「习惯」里的 Java 走。</div>
          </FluentSettingsCard>

          <FluentSettingsCard
            title="内存管理"
            :description="memorySummary"
            icon="ram-20-regular"
          >
            <SegmentedControl
              v-model="memoryMode"
              :items="memoryModeOptions"
              aria-label="内存模式"
            />
            <div v-if="setup.memoryMode === 'custom'" class="setup-memory-row">
              <FluentSlider
                v-model="setupMemory"
                :min="1024"
                :max="32768"
                :step="512"
                :show-value="false"
                class="grow"
              />
              <strong class="setup-memory-value">
                {{ (setupMemory / 1024).toFixed(1) }} GB
              </strong>
            </div>
            <div class="setup-field">
              <span>垃圾回收</span>
              <FluentComboBox
                v-model="setup.gcMode"
                :items="gcModeOptions"
                class="grow"
              />
            </div>
            <div class="setup-toggle-grid">
              <FluentToggleSwitch v-model="setup.memoryOptimize" label="内存优化" />
              <FluentToggleSwitch v-model="setup.disableLwjglUnsafe" label="禁用 LWJGL Unsafe" />
              <FluentToggleSwitch
                v-model="setup.useHighPerformanceGpu"
                label="使用高性能显卡"
              />
            </div>
            <div class="setup-note">
              内存优化会给 G1 配上更稳的参数；禁用 Unsafe 和独显偏好只在需要时打开。
            </div>
          </FluentSettingsCard>

          <FluentSettingsCard
            title="版本隔离"
            description="隔离后，这个世界的模组、存档、资源包和光影都会住在自己的小房间里。"
            icon="folder-20-regular"
          >
            <FluentToggleSwitch
              v-model="isolationEnabled"
              :disabled="isolationBusy"
              label="单独存放这个版本的内容"
            />
            <div class="setup-note">
              {{
                instance.isolated
                  ? `现在的内容目录是 ${instance.contentDir}`
                  : '现在和游戏根目录共用 mods、saves 等文件夹。'
              }}
            </div>
            <div v-if="isolationMessage" class="setup-isolation-message">
              {{ isolationMessage }}
            </div>
            <div class="setup-note">
              关闭前会先检查文件夹是不是空的；里面有东西时，人家不会替你删。
            </div>
          </FluentSettingsCard>

          <FluentSettingsCard
            title="高级选项"
            description="只对这个世界生效；留空就跟随启动器的默认值。"
            icon="code-20-regular"
          >
            <div class="setup-field">
              <span>JVM 参数</span>
              <FluentTextBox
                v-model="setup.jvmArgs"
                placeholder="-XX:+UseG1GC -XX:MaxGCPauseMillis=50 …"
                class="grow"
              />
            </div>
            <div class="setup-field">
              <span>游戏参数</span>
              <FluentTextBox
                v-model="setup.gameArgs"
                placeholder="--width 1280 --height 800 …"
                class="grow"
              />
            </div>
            <div class="setup-field">
              <span>启动前执行命令</span>
              <FluentTextBox
                v-model="setup.preLaunchCommand"
                placeholder="例如同步配置的小脚本；留空就不执行"
                class="grow"
              />
            </div>
            <div class="setup-field">
              <span>服务器登录方式</span>
              <SegmentedControl
                v-model="setup.serverLogin"
                :items="serverLoginOptions"
                aria-label="服务器登录方式"
              />
            </div>
            <div class="setup-note">
              「正版 / 离线」只改发给服务器的登录标记；正版服务器仍然需要有效的微软会话。
            </div>
          </FluentSettingsCard>
        </div>

        <div class="setup-foot">
          <span class="setup-state">
            {{ setupSaving ? '人家在收好……' : setupMessage || '修改会自动收好' }}
          </span>
          <span v-if="instance.javaVersion > (app.activeJava?.major ?? 0)" class="setup-warning">
            这个世界建议 Java {{ instance.javaVersion }} 以上。
          </span>
        </div>
      </template>

      <template v-else>
        <div class="resource-head">
          <div class="section-title">{{ activeTabLabel }}</div>
          <div class="resource-head-actions">
            <span v-if="selectedPaths.length" class="selected-count">
              选中 {{ selectedPaths.length }} 件
            </span>
            <FluentButton
              variant="subtle"
              size="sm"
              :disabled="!selectableResources.length"
              @click="toggleSelectAll"
            >
              {{ allSelected ? '取消全选' : '全选' }}
            </FluentButton>
            <FluentButton variant="subtle" size="sm" @click="loadResources(tab)">
              <FluentIcon icon="arrow-clockwise-16-regular" :width="14" />
              再看一眼
            </FluentButton>
          </div>
        </div>

        <div v-if="tab === 'mod'" class="mod-filter">
          <div class="mod-search-row">
            <FluentTextBox
              v-model="modSearch"
              placeholder="搜索模组名称、modId 或文件名……"
              clearable
              class="mod-search-box"
            />
            <FluentButton
              variant="secondary"
              size="sm"
              :disabled="checkingUpdates"
              @click="checkUpdates"
            >
              <FluentIcon icon="arrow-clockwise-20-regular" :width="14" />
              {{
                checkingUpdates
                  ? `正在检查 ${updateProgress.done}/${updateProgress.total}……`
                  : '检查更新'
              }}
            </FluentButton>
          </div>
          <SegmentedControl
            v-model="modFilterModel"
            :items="modFilterOptions"
            aria-label="模组筛选"
          />
        </div>

        <FluentCard v-if="tab === 'mod' && modIssues.length" class="mod-issues">
          <div class="mod-issues-head">
            <div class="mod-issues-title">
              <FluentIcon icon="warning-20-regular" :width="17" />
              人家发现了几件需要留意的事
            </div>
            <span class="rl-chip">{{ modIssues.length }} 条</span>
          </div>
          <div class="mod-issue-list">
            <div
              v-for="(issue, index) in modIssues"
              :key="`${issue.kind}-${index}`"
              class="mod-issue"
              :class="issue.kind"
            >
              <span class="mod-issue-dot" />
              <div class="mod-issue-copy">
                <strong>{{ issue.modName }}</strong>
                <span>{{ issue.message }}</span>
              </div>
            </div>
          </div>
        </FluentCard>

        <FluentCard v-if="loadingResources" class="resource-loading">
          <FluentIcon icon="arrow-clockwise-20-regular" :width="18" class="spin" />
          人家正在翻开这些页……
        </FluentCard>

        <template v-else-if="visibleResources.length">
          <div class="resource-list">
          <FluentCard
            v-for="item in visibleResources"
            :key="item.path"
            class="resource-item"
            @contextmenu.prevent="openModMenu(item, $event)"
          >
            <input
              type="checkbox"
              class="resource-check"
              :checked="isSelected(item.path)"
              :disabled="item.kind === 'save' || batchBusy"
              :aria-label="`选择 ${item.name}`"
              @change="toggleSelect(item.path)"
            />
            <div class="resource-icon">
              <img v-if="item.icon" :src="resourceIcon(item.icon)" alt="" loading="lazy" />
              <FluentIcon
                v-else
                :icon="
                  item.kind === 'shaderpack'
                    ? 'sparkle-20-regular'
                    : item.kind === 'resourcepack'
                      ? 'image-20-regular'
                      : item.kind === 'save'
                        ? 'save-20-regular'
                        : 'puzzle-piece-20-regular'
                "
                :width="18"
              />
            </div>
            <div class="resource-copy">
              <div class="resource-name">{{ item.name }}</div>
              <div class="resource-desc">{{ item.description || item.path }}</div>
              <div v-if="item.modId" class="resource-meta">
                <span class="rl-mono">{{ item.modId }}</span>
                <span v-if="item.version">· {{ item.version }}</span>
                <span v-if="item.loader">· {{ item.loader }}</span>
                <span v-if="item.dependencies?.length">· 需要 {{ item.dependencies.join('、') }}</span>
              </div>
            </div>
            <span
              v-if="updatablePaths.includes(item.path)"
              class="rl-chip accent"
              title="Modrinth 上有更新的版本"
            >
              可更新
            </span>
            <span class="resource-size">{{ formatBytes(item.size) }}</span>
            <button
              v-if="item.kind === 'mod'"
              class="resource-toggle"
              type="button"
              title="详情 / 更新"
              @click.stop="openModDetails(item)"
            >
              <FluentIcon icon="info-20-regular" :width="15" />
            </button>
            <button
              v-if="item.kind !== 'save'"
              class="resource-toggle"
              type="button"
              :title="item.enabled ? '先把它收起来' : '让它回来'"
              :disabled="togglingPath === item.path"
              @click="toggleResource(item)"
            >
              <FluentIcon
                :icon="item.enabled ? 'eye-off-16-regular' : 'eye-16-regular'"
                :width="15"
              />
            </button>
            <span class="rl-chip" :class="{ accent: item.enabled }">
              {{ item.enabled ? '已启用' : '已停用' }}
            </span>
          </FluentCard>
        </div>

        <div v-if="selectedPaths.length" class="batch-bar">
          <span class="batch-count">选中 {{ selectedPaths.length }} 件</span>
          <div class="batch-actions">
            <FluentButton
              variant="secondary"
              size="sm"
              :disabled="batchBusy"
              @click="applyBatch(true)"
            >
              放回来
            </FluentButton>
            <FluentButton
              variant="secondary"
              size="sm"
              :disabled="batchBusy"
              @click="applyBatch(false)"
            >
              先收起
            </FluentButton>
            <FluentButton
              variant="danger"
              size="sm"
              :disabled="batchBusy"
              @click="deleteBatch"
            >
              {{ deleteArmed ? '确认移入回收站' : '移入回收站' }}
            </FluentButton>
            <FluentButton
              variant="subtle"
              size="sm"
              :disabled="batchBusy"
              @click="clearSelection"
            >
              取消选择
            </FluentButton>
          </div>
        </div>
        </template>

        <FluentCard v-else class="resource-empty">
          <FluentEmptyState
            icon="folder-20-regular"
            :title="`这个世界还没有本地${activeTabLabel}呢`"
            description="把喜欢的东西放进对应的小抽屉，再点「再看一眼」……涟漪只替你整理，不会替你去取。"
          />
        </FluentCard>
      </template>
    </template>

    <FluentCard v-else class="detail-missing">
      <FluentEmptyState
        icon="apps-list-20-regular"
        title="没有找到这个世界呢"
        description="它也许搬家了，也许只是人家还没找到……要回去看看吗？"
      />
      <div class="missing-actions">
        <FluentButton variant="primary" @click="router.push('/instances')">回到世界列表</FluentButton>
      </div>
    </FluentCard>
  </div>

  <Teleport to="body">
    <div v-if="modMenu" class="mod-menu-overlay" @click="closeModMenu">
      <div
        class="mod-menu"
        :style="{ left: `${modMenu.x}px`, top: `${modMenu.y}px` }"
        @click.stop
      >
        <button type="button" @click="openModDetails(modMenu.item)">详情 / 更新</button>
        <button
          type="button"
          @click="toggleResource(modMenu.item); closeModMenu()"
        >
          {{ modMenu.item.enabled ? '禁用这个 Mod' : '重新启用' }}
        </button>
      </div>
    </div>
  </Teleport>

  <ModLookupDialog
    :open="modLookupOpen"
    :mod="modLookupTarget"
    :game-version="instance?.version ?? ''"
    :loader="instance?.loader.toLowerCase() ?? ''"
    @close="modLookupOpen = false"
    @select="selectLookupProject"
  />

  <ModInstallDialog
    v-model:open="modDialogOpen"
    :project="modDialogProject"
    kind="mod"
  />
</template>

<style scoped>
.detail-back {
  margin-bottom: 12px;
}

.detail-hero {
  display: flex;
  align-items: center;
  gap: 18px;
  padding: 24px;
  border-radius: 18px;
  background:
    radial-gradient(circle at 88% 10%, color-mix(in srgb, var(--accent) 18%, transparent), transparent 34%),
    color-mix(in srgb, var(--bg-card) 90%, transparent);
}

.detail-icon {
  width: 64px;
  height: 64px;
  border-radius: 18px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: linear-gradient(145deg, color-mix(in srgb, var(--accent) 86%, #fff 14%), color-mix(in srgb, var(--accent) 46%, #ffd4e8 54%));
  color: #fff;
  box-shadow: 0 16px 34px -18px color-mix(in srgb, var(--accent) 70%, transparent);
  flex-shrink: 0;
}

.detail-copy {
  flex: 1;
  min-width: 0;
}

.detail-kicker {
  font-size: 9.5px;
  letter-spacing: 1.7px;
  color: var(--text-muted);
  font-weight: 600;
}

.detail-copy h1 {
  margin-top: 3px;
  font-size: 24px;
  font-weight: 650;
  color: var(--text-primary);
}

.detail-chips {
  display: flex;
  gap: 7px;
  margin-top: 9px;
  flex-wrap: wrap;
}

.detail-actions {
  display: flex;
  gap: 8px;
  flex-shrink: 0;
}

.detail-tabs {
  margin: 18px 0 14px;
}

.detail-alert {
  margin-bottom: 14px;
}

.overview-grid {
  align-items: stretch;
}

.overview-card {
  padding: 20px;
}

.overview-title {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-secondary);
  margin-bottom: 12px;
}

.overview-rows {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.overview-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding-bottom: 9px;
  border-bottom: 1px solid var(--border-subtle);
  font-size: 12px;
  color: var(--text-muted);
}

.overview-row:last-child {
  border-bottom: 0;
  padding-bottom: 0;
}

.overview-row strong {
  min-width: 0;
  max-width: 68%;
  color: var(--text-primary);
  font-weight: 500;
  text-align: right;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.content-stats {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
}

.content-stat {
  padding: 14px 10px;
  border-radius: 12px;
  text-align: center;
  background: color-mix(in srgb, var(--accent) 7%, transparent);
  border: 1px solid color-mix(in srgb, var(--accent) 12%, transparent);
}

.content-stat strong {
  display: block;
  font-family: var(--font-num);
  font-size: 24px;
  font-weight: 650;
  color: var(--accent);
}

.content-stat span {
  display: block;
  margin-top: 2px;
  font-size: 10.5px;
  color: var(--text-muted);
}

.overview-note {
  margin-top: 14px;
  font-size: 11px;
  line-height: 1.7;
  color: var(--text-muted);
}

.overview-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 14px;
  flex-wrap: wrap;
}

.export-note {
  margin-top: 10px;
  font-size: 10.5px;
  line-height: 1.6;
  color: var(--text-muted);
  word-break: break-all;
}

.export-error {
  margin-top: 10px;
  padding: 8px 10px;
  border: 1px solid rgba(196, 43, 28, 0.14);
  border-radius: 8px;
  background: rgba(196, 43, 28, 0.04);
  color: #a52a1c;
  font-size: 10.5px;
  line-height: 1.6;
}

.setup-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.setup-control {
  margin-top: 10px;
}

.setup-java-row {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 10px;
}

.setup-java-row > .grow {
  flex: 1;
  min-width: 0;
}

.setup-note {
  margin-top: 8px;
  font-size: 10.5px;
  line-height: 1.6;
  color: var(--text-muted);
  overflow-wrap: anywhere;
}

.setup-memory-row {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-top: 12px;
}

.setup-memory-value {
  min-width: 62px;
  text-align: right;
  font-family: var(--font-num);
  font-size: 12px;
  color: var(--accent);
}

.setup-field {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-top: 10px;
}

.setup-field > span {
  flex: 0 0 112px;
  font-size: 10.5px;
  color: var(--text-secondary);
}

.setup-field > .grow {
  flex: 1;
  min-width: 0;
}

.setup-toggle-grid {
  display: flex;
  flex-wrap: wrap;
  gap: 10px 20px;
  margin-top: 14px;
}

.setup-isolation-message {
  margin-top: 9px;
  padding: 7px 9px;
  border-radius: 8px;
  border: 1px solid color-mix(in srgb, var(--accent) 18%, transparent);
  background: var(--rl-accent-soft);
  color: var(--text-secondary);
  font-size: 10.5px;
  line-height: 1.6;
}

.setup-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
  margin-top: 12px;
  font-size: 10.5px;
  color: var(--text-muted);
}

.setup-state {
  color: var(--text-muted);
}

.setup-warning {
  color: #c78322;
}

.resource-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.resource-head .section-title {
  flex: 1;
  margin-top: 4px;
}

.resource-head-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}

.mod-filter {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin: 10px 0 12px;
}

.mod-search-row {
  display: flex;
  align-items: center;
  gap: 10px;
}

.mod-search-box {
  flex: 1;
  min-width: 0;
}

.mod-search-row .fluent-button {
  flex-shrink: 0;
}

.mod-filter :deep(.segmented-control) {
  width: 100%;
  min-width: 0;
}

.mod-issues {
  margin-bottom: 12px;
  padding: 16px 18px;
}

.mod-issues-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 10px;
}

.mod-issues-title {
  display: flex;
  align-items: center;
  gap: 7px;
  font-size: 12.5px;
  font-weight: 600;
  color: var(--text-primary);
}

.mod-issue-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.mod-issue {
  display: flex;
  align-items: flex-start;
  gap: 9px;
  padding: 8px 10px;
  border: 1px solid var(--border-subtle);
  border-radius: 8px;
  background: color-mix(in srgb, var(--accent) 4%, transparent);
}

.mod-issue-dot {
  width: 6px;
  height: 6px;
  margin-top: 5px;
  border-radius: 999px;
  background: var(--accent);
  flex-shrink: 0;
}

.mod-issue.missing-dependency,
.mod-issue.conflict {
  border-color: rgba(196, 43, 28, 0.15);
  background: rgba(196, 43, 28, 0.035);
}

.mod-issue.missing-dependency .mod-issue-dot,
.mod-issue.conflict .mod-issue-dot {
  background: #c42b1c;
}

.mod-issue.duplicate,
.mod-issue.disabled-dependency {
  border-color: rgba(199, 131, 34, 0.16);
  background: rgba(199, 131, 34, 0.04);
}

.mod-issue.duplicate .mod-issue-dot,
.mod-issue.disabled-dependency .mod-issue-dot {
  background: #c78322;
}

.mod-issue-copy {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.mod-issue-copy strong {
  font-size: 11.5px;
  color: var(--text-primary);
}

.mod-issue-copy span {
  font-size: 10.5px;
  line-height: 1.6;
  color: var(--text-muted);
}

.resource-meta {
  margin-top: 2px;
  font-size: 9.5px;
  color: var(--text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.selected-count {
  font-size: 10.5px;
  color: var(--accent);
}

.resource-check {
  width: 14px;
  height: 14px;
  accent-color: var(--accent);
  cursor: pointer;
  flex-shrink: 0;
}

.resource-check:disabled {
  opacity: 0.35;
  cursor: not-allowed;
}

.batch-bar {
  position: sticky;
  bottom: 12px;
  z-index: 5;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-top: 10px;
  padding: 10px 12px;
  border: 1px solid var(--border-strong);
  border-radius: 10px;
  background: color-mix(in srgb, var(--bg-card-solid) 88%, transparent);
  box-shadow: var(--shadow-4);
  flex-wrap: wrap;
}

.batch-count {
  font-size: 11px;
  color: var(--text-secondary);
}

.batch-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}

.resource-loading {
  padding: 0;
  color: var(--text-muted);
  font-size: 12px;
}

.resource-loading :deep(.fluent-card-content) {
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 22px;
}

.resource-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.resource-item {
  padding: 0;
}

.resource-item :deep(.fluent-card-content) {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 14px;
}

.resource-icon {
  width: 34px;
  height: 34px;
  border-radius: 10px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  background: var(--rl-accent-soft);
  color: var(--accent);
  flex-shrink: 0;
}

.resource-icon img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.resource-copy {
  flex: 1;
  min-width: 0;
}

.resource-name {
  font-size: 12.5px;
  font-weight: 600;
  color: var(--text-primary);
}

.resource-desc {
  margin-top: 2px;
  font-size: 10.5px;
  color: var(--text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.resource-size {
  font-size: 10.5px;
  color: var(--text-muted);
  flex-shrink: 0;
}

.resource-toggle {
  width: 28px;
  height: 28px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 1px solid transparent;
  border-radius: 8px;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
  transition: background 0.15s ease, border-color 0.15s ease, color 0.15s ease;
}

.resource-toggle:hover:not(:disabled) {
  background: var(--bg-hover);
  border-color: var(--border-subtle);
  color: var(--accent);
}

.resource-toggle:disabled {
  opacity: 0.45;
  cursor: wait;
}

.resource-empty,
.detail-missing {
  padding: 18px;
}

.detail-missing {
  margin-top: 30px;
}

.missing-actions {
  display: flex;
  justify-content: center;
  padding-bottom: 24px;
}

.spin {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  to { transform: rotate(360deg); }
}

@media (max-width: 900px) {
  .detail-hero {
    flex-wrap: wrap;
  }

  .detail-actions {
    width: 100%;
  }

  .detail-actions :deep(.fluent-btn) {
    flex: 1;
  }

  .content-stats {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .setup-grid {
    grid-template-columns: minmax(0, 1fr);
  }

  .setup-foot {
    align-items: flex-start;
    flex-direction: column;
  }

  .resource-head {
    align-items: flex-start;
    flex-direction: column;
    gap: 8px;
  }

  .batch-bar {
    align-items: stretch;
    flex-direction: column;
  }
}

.mod-menu-overlay {
  position: fixed;
  inset: 0;
  z-index: 320;
}

.mod-menu {
  position: fixed;
  min-width: 168px;
  padding: 4px;
  border: 1px solid var(--border-strong);
  border-radius: 10px;
  background: var(--bg-card-solid);
  box-shadow: var(--shadow-8);
}

.mod-menu button {
  width: 100%;
  padding: 8px 10px;
  border: 0;
  border-radius: 7px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 11px;
  text-align: left;
  cursor: pointer;
}

.mod-menu button:hover {
  background: var(--bg-hover);
  color: var(--accent);
}
</style>
