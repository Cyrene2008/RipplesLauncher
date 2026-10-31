<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { open as openDialog } from '@tauri-apps/plugin-dialog'
import {
  FluentButton,
  FluentCard,
  FluentComboBox,
  FluentIcon,
  FluentInfoBar,
  FluentTextBox,
} from 'vue-fluent-widgets'
import SegmentedControl from '@/components/SegmentedControl.vue'
import { bridge, isTauri } from '@/lib/bridge'
import { useAppStore } from '@/stores/app'
import { useDownloadStore } from '@/stores/download'
import { useSettingsStore } from '@/stores/settings'
import type { InstallProject, ModrinthTranslation, ModrinthVersionInfo } from '@/types'

const props = defineProps<{
  open: boolean
  project: InstallProject | null
  kind: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

const app = useAppStore()
const settings = useSettingsStore()
const downloads = useDownloadStore()

const versions = ref<ModrinthVersionInfo[]>([])
const loading = ref(false)
const error = ref('')
const selectedId = ref('')
const targetMode = ref<'instance' | 'custom'>('instance')
const targetInstanceId = ref('')
const customDir = ref('')
const gameFilter = ref('')
const installing = ref(false)
const translated = ref('')
const original = ref('')

const modeOptions = [
  { label: '当前世界', value: 'instance' },
  { label: '自定义目录', value: 'custom' },
]

const isModpack = computed(() => props.kind === 'modpack')
const isMod = computed(() => props.kind === 'mod')

const instanceOptions = computed(() =>
  app.instances.map((item) => ({
    label: `${item.name} · ${item.version}${item.loader ? ` · ${item.loader}` : ''}`,
    value: item.id,
  })),
)

const selectedInstance = computed(
  () => app.instances.find((item) => item.id === targetInstanceId.value) ?? null,
)
const selectedVersion = computed(
  () => versions.value.find((version) => version.id === selectedId.value) ?? null,
)

const gameFilters = computed(() => {
  const unique = new Set<string>()
  for (const version of versions.value) {
    for (const game of version.gameVersions) unique.add(game)
  }
  return [...unique].sort((a, b) => compareGameVersion(b, a)).slice(0, 18)
})

const visibleVersions = computed(() => {
  if (!gameFilter.value) return versions.value
  return versions.value.filter((version) => version.gameVersions.includes(gameFilter.value))
})

const targetRoot = computed(() => {
  if (targetMode.value === 'custom') return normalizeRoot(customDir.value)
  if (isModpack.value) {
    return selectedInstance.value?.gameDir || settings.gameDirectory || ''
  }
  return (
    selectedInstance.value?.contentDir ||
    selectedInstance.value?.gameDir ||
    settings.gameDirectory ||
    ''
  )
})

const targetFolder = computed(() => {
  if (props.kind === 'resourcepack') return 'resourcepacks'
  if (props.kind === 'shader') return 'shaderpacks'
  if (props.kind === 'datapack') return '最近存档\\datapacks'
  return 'mods'
})

const targetPath = computed(() => {
  if (isModpack.value) return targetRoot.value || '还没有选择游戏目录'
  if (!targetRoot.value) return '还没有选择游戏目录'
  return `${targetRoot.value}\\${targetFolder.value}`
})

const compatible = computed(() => {
  const version = selectedVersion.value
  const instance = selectedInstance.value
  if (!version || !instance) return true
  const gameOk =
    version.gameVersions.length === 0 || version.gameVersions.includes(instance.version)
  if (!isMod.value && !isModpack.value) return gameOk
  const loader = instance.loader.toLowerCase()
  const loaderOk =
    version.loaders.length === 0 ||
    loader === '' ||
    loader === '原版' ||
    version.loaders.some((item) => item.toLowerCase() === loader)
  return gameOk && loaderOk
})

function normalizeRoot(value: string): string {
  return value.trim().replace(/[\\/]+$/, '').replace(/[\\/]mods$/i, '')
}

function compareGameVersion(left: string, right: string): number {
  const parse = (value: string): number[] =>
    value
      .replace(/^v/i, '')
      .split(/[^0-9]+/)
      .filter(Boolean)
      .map(Number)
  const a = parse(left)
  const b = parse(right)
  const length = Math.max(a.length, b.length)
  for (let index = 0; index < length; index += 1) {
    const difference = (a[index] ?? 0) - (b[index] ?? 0)
    if (difference !== 0) return difference
  }
  return left.localeCompare(right)
}

function pickBestVersion(): string {
  const instance = selectedInstance.value
  if (!instance) return versions.value[0]?.id ?? ''
  const loader = instance.loader.toLowerCase()
  const exact = versions.value.find(
    (version) =>
      version.gameVersions.includes(instance.version) &&
      (version.loaders.length === 0 ||
        loader === '' ||
        version.loaders.some((item) => item.toLowerCase() === loader)),
  )
  if (exact) return exact.id
  const gameOnly = versions.value.find((version) =>
    version.gameVersions.includes(instance.version),
  )
  return gameOnly?.id ?? versions.value[0]?.id ?? ''
}

function useLastDirectoryIfMismatch(): void {
  if (compatible.value || !settings.lastModDirectory) return
  targetMode.value = 'custom'
  customDir.value = settings.lastModDirectory
}

async function loadVersions(): Promise<void> {
  if (!props.project) return
  loading.value = true
  error.value = ''
  versions.value = []
  translated.value = ''
  original.value = ''
  try {
    let rows: ModrinthTranslation[] = []
    if (props.project.source === 'modrinth') {
      try {
        rows = await bridge.translateModrinth([props.project.projectId])
      } catch {
        rows = []
      }
    }
    const row = rows[0]
    if (row?.translated) {
      translated.value = row.translated
      original.value = row.original
    }
    const instance = selectedInstance.value
    versions.value =
      props.project.source === 'curseforge'
        ? await bridge.fetchCurseForgeFiles(
            props.project.projectId,
            instance?.version ?? '',
            instance?.loader.toLowerCase() ?? '',
          )
        : await bridge.fetchModrinthVersions(props.project.projectId)
    selectedId.value = pickBestVersion()
    if (instance) {
      gameFilter.value = versions.value.some((version) =>
        version.gameVersions.includes(instance.version),
      )
        ? instance.version
        : versions.value[0]?.gameVersions[0] ?? ''
    } else {
      gameFilter.value = versions.value[0]?.gameVersions[0] ?? ''
    }
    useLastDirectoryIfMismatch()
  } catch (caught) {
    error.value = caught instanceof Error ? caught.message : String(caught)
  } finally {
    loading.value = false
  }
}

function reset(): void {
  versions.value = []
  selectedId.value = ''
  error.value = ''
  loading.value = false
  installing.value = false
  targetMode.value = 'instance'
  targetInstanceId.value = app.activeInstanceId || app.instances[0]?.id || ''
  customDir.value = settings.lastModDirectory
  gameFilter.value = ''
}

watch(
  () => props.open,
  (value) => {
    if (value) {
      reset()
      void loadVersions()
    }
  },
  { immediate: true },
)

watch(
  () => props.project?.projectId,
  () => {
    if (props.open) {
      reset()
      void loadVersions()
    }
  },
)

watch([selectedId, targetInstanceId], () => {
  useLastDirectoryIfMismatch()
})

watch(targetMode, (value) => {
  if (value === 'custom' && !customDir.value) customDir.value = settings.lastModDirectory
})

function close(): void {
  emit('update:open', false)
}

async function chooseDirectory(): Promise<void> {
  if (!isTauri()) {
    targetMode.value = 'custom'
    return
  }
  try {
    const selected = await openDialog({
      directory: true,
      multiple: false,
      title: '选择安装目录',
    })
    if (typeof selected === 'string') {
      customDir.value = normalizeRoot(selected)
      targetMode.value = 'custom'
    }
  } catch (caught) {
    error.value = caught instanceof Error ? caught.message : String(caught)
  }
}

function sanitizeName(value: string): string {
  return value
    .replace(/[<>:"/\\|?*]/g, '')
    .replace(/\s+/g, ' ')
    .trim()
    .replace(/\.+$/g, '')
    .slice(0, 120)
}

function targetNameFor(version: ModrinthVersionInfo): string | undefined {
  if (isModpack.value) return undefined
  const file =
    version.files.find((item) => item.primary) ?? version.files[0] ?? null
  const original = file?.filename ?? `${props.project?.slug ?? 'mod'}-${version.versionNumber}.jar`
  const extension = original.match(/\.[a-z0-9]+$/i)?.[0] ?? ''
  const title = sanitizeName(props.project?.title || props.project?.slug || 'mod')
  const style = settings.modFileNameStyle
  if (style === 'keep') return original
  if (style === 'brackets') return sanitizeName(`【${title}】${original}`)
  if (style === 'plain') return sanitizeName(`${title}${extension}`)
  return sanitizeName(`${title}-${version.versionNumber}${extension}`)
}

function formatSize(bytes: number): string {
  if (!bytes) return '大小未知'
  if (bytes >= 1024 * 1024) return `${(bytes / 1024 / 1024).toFixed(1)} MB`
  if (bytes >= 1024) return `${(bytes / 1024).toFixed(0)} KB`
  return `${bytes} B`
}

function formatDate(value: string): string {
  if (!value) return ''
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return ''
  return date.toLocaleDateString('zh-CN', { year: 'numeric', month: '2-digit', day: '2-digit' })
}

function channelLabel(value: string): string {
  if (value === 'beta') return '测试版'
  if (value === 'alpha') return '开发版'
  return '正式版'
}

async function install(): Promise<void> {
  if (!props.project || !selectedVersion.value || !targetRoot.value || installing.value) return
  installing.value = true
  error.value = ''
  try {
    if (props.project.source === 'curseforge') {
      await downloads.startCurseForge({
        projectId: props.project.projectId,
        fileId: selectedVersion.value.id,
        gameDir: targetRoot.value,
        kind: props.kind,
        targetName: targetNameFor(selectedVersion.value),
      })
    } else {
      await downloads.startModrinth({
        projectId: props.project.projectId,
        gameDir: targetRoot.value,
        kind: props.kind,
        gameVersion: selectedVersion.value.gameVersions[0] ?? '',
        loader: selectedVersion.value.loaders[0] ?? '',
        versionId: selectedVersion.value.id,
        targetName: targetNameFor(selectedVersion.value),
        threads: settings.downloadThreads,
      })
    }
    settings.lastModDirectory = targetRoot.value
    app.setNotice({
      severity: 'info',
      title: '人家去把它带回来',
      message: `${props.project.title} 会从 Modrinth 官方源下载到 ${targetPath.value}。`,
    })
    close()
  } catch (caught) {
    error.value = caught instanceof Error ? caught.message : String(caught)
  } finally {
    installing.value = false
  }
}
</script>

<template>
  <Teleport to="body">
    <Transition name="install-dialog">
      <div v-if="open && project" class="install-overlay" @click.self="close">
        <section class="install-dialog" role="dialog" aria-modal="true" aria-label="安装内容">
          <header class="install-header">
            <button type="button" class="install-back" aria-label="关闭" @click="close">
              <FluentIcon icon="arrow-left-20-regular" :width="16" />
            </button>
            <span class="install-icon">
              <img v-if="project.iconUrl" :src="project.iconUrl" alt="" />
              <FluentIcon v-else icon="apps-20-regular" :width="24" />
            </span>
            <div class="install-title">
              <div class="install-kicker">准备安装</div>
              <h2>{{ project.title }}</h2>
              <p>{{ translated || project.description }}</p>
              <p v-if="translated && original" class="install-original">{{ original }}</p>
              <div class="install-tags">
                <span v-for="loader in project.loaders.slice(0, 4)" :key="loader" class="install-tag">
                  {{ loader }}
                </span>
                <span class="install-tag">
                  {{ project.downloads.toLocaleString('zh-CN') }} 次下载
                </span>
              </div>
            </div>
          </header>

          <div class="install-body">
            <FluentInfoBar
              v-if="error"
              severity="error"
              title="这一步没有站稳……"
              :message="error"
              :closable="false"
            />

            <FluentCard class="install-target">
              <div class="target-head">
                <div>
                  <div class="target-kicker">安装到哪里</div>
                  <p>默认跟着当前世界；也可以单独挑一个目录。</p>
                </div>
                <SegmentedControl v-model="targetMode" :items="modeOptions" aria-label="安装位置" />
              </div>

              <div v-if="targetMode === 'instance'" class="target-row">
                <FluentComboBox
                  v-model="targetInstanceId"
                  :items="instanceOptions"
                  placeholder="选择一个世界"
                />
              </div>
              <div v-else class="target-row">
                <FluentTextBox
                  v-model="customDir"
                  placeholder="例如 D:\\Minecraft\\.minecraft"
                  clearable
                />
                <FluentButton variant="secondary" @click="chooseDirectory">
                  <FluentIcon icon="folder-20-regular" :width="15" />
                  选择目录
                </FluentButton>
              </div>

              <div class="target-path">
                <FluentIcon icon="folder-open-20-regular" :width="14" />
                <span>{{ targetPath }}</span>
              </div>

              <div v-if="!compatible" class="target-warning">
                <FluentIcon icon="warning-20-regular" :width="15" />
                <span>
                  这个版本和当前世界的版本/加载器不匹配；人家已经把目标切到上次保存的 Mod
                  目录，伙伴也可以手动改。
                </span>
              </div>
            </FluentCard>

            <div class="version-head">
              <div>
                <div class="target-kicker">选择版本</div>
                <p>按游戏版本筛选；默认挑和当前世界最合拍的那一个。</p>
              </div>
              <span class="version-count">{{ visibleVersions.length }} 个</span>
            </div>

            <div v-if="gameFilters.length" class="game-filter">
              <button
                v-for="game in gameFilters"
                :key="game"
                type="button"
                class="game-chip"
                :class="{ active: gameFilter === game }"
                @click="gameFilter = gameFilter === game ? '' : game"
              >
                {{ game }}
              </button>
            </div>

            <div v-if="loading" class="version-loading">
              <span class="skeleton-line wide" />
              <span class="skeleton-line" />
              <span class="skeleton-line" />
            </div>

            <div v-else class="version-list">
              <button
                v-for="version in visibleVersions"
                :key="version.id"
                type="button"
                class="version-row"
                :class="{ selected: selectedId === version.id }"
                @click="selectedId = version.id"
              >
                <span class="version-check">
                  <FluentIcon
                    :icon="
                      selectedId === version.id
                        ? 'checkmark-circle-20-regular'
                        : 'circle-20-regular'
                    "
                    :width="18"
                  />
                </span>
                <span class="version-copy">
                  <strong>{{ version.versionNumber }}</strong>
                  <span class="version-meta">
                    {{ version.gameVersions.slice(0, 4).join(' · ') || '未标注游戏版本' }}
                    <template v-if="version.loaders.length">
                      · {{ version.loaders.join(' / ') }}
                    </template>
                  </span>
                  <span class="version-sub">
                    {{ channelLabel(version.versionType) }}
                    <template v-if="version.datePublished">
                      · {{ formatDate(version.datePublished) }}
                    </template>
                    <template v-if="version.files[0]">
                      · {{ formatSize(version.files[0].size) }}
                    </template>
                  </span>
                </span>
                <span class="version-downloads">
                  {{ version.downloads.toLocaleString('zh-CN') }}
                </span>
              </button>
              <div v-if="!visibleVersions.length && !loading" class="version-empty">
                这个筛选下还没有版本，换一个游戏版本看看？
              </div>
            </div>
          </div>

          <footer class="install-footer">
            <div class="footer-path">
              <span>安装到</span>
              <strong :title="targetPath">{{ targetPath }}</strong>
            </div>
            <FluentButton
              variant="primary"
              :disabled="!selectedVersion || !targetRoot || installing"
              @click="install"
            >
              <FluentIcon icon="arrow-download-20-regular" :width="16" />
              {{ installing ? '准备中……' : '开始安装' }}
            </FluentButton>
          </footer>
        </section>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.install-overlay {
  position: fixed;
  inset: 0;
  z-index: 200;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
  background: color-mix(in srgb, var(--accent) 8%, rgba(34, 20, 31, 0.28));
  backdrop-filter: blur(14px);
}

.install-dialog {
  width: min(920px, calc(100vw - 32px));
  height: min(760px, calc(100vh - 32px));
  display: flex;
  flex-direction: column;
  min-height: 0;
  overflow: hidden;
  border: 1px solid var(--border-subtle);
  border-radius: 20px;
  background: color-mix(in srgb, var(--bg-card-solid) 96%, transparent);
  box-shadow: 0 30px 80px -30px rgba(66, 27, 54, 0.45);
}

.install-header {
  display: flex;
  align-items: flex-start;
  gap: 13px;
  padding: 22px 24px 16px;
  border-bottom: 1px solid var(--border-subtle);
}

.install-back {
  width: 32px;
  height: 32px;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 0;
  border-radius: 9px;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
}

.install-back:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.install-icon {
  width: 58px;
  height: 58px;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border-radius: 14px;
  background: var(--rl-accent-soft);
  color: var(--accent);
}

.install-icon img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.install-title {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.install-kicker,
.target-kicker {
  color: var(--accent);
  font-size: 10px;
  font-weight: 650;
  letter-spacing: 0.08em;
}

.install-title h2 {
  margin: 0;
  color: var(--text-primary);
  font-size: 22px;
  line-height: 1.2;
}

.install-title p {
  margin: 0;
  color: var(--text-muted);
  font-size: 11.5px;
  line-height: 1.6;
}

.install-original {
  opacity: 0.65;
  font-size: 10px !important;
}

.install-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
  margin-top: 3px;
}

.install-tag {
  padding: 2px 7px;
  border-radius: 999px;
  background: var(--bg-hover);
  color: var(--text-muted);
  font-size: 9.5px;
}

.install-body {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overflow-x: hidden;
  padding: 16px 24px 22px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.install-target {
  padding: 16px 18px;
}

.target-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 18px;
}

.target-head p,
.version-head p {
  margin: 3px 0 0;
  color: var(--text-muted);
  font-size: 10.5px;
}

.target-row {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 12px;
}

.target-row > :first-child {
  flex: 1;
  min-width: 0;
}

.target-path {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-top: 9px;
  color: var(--text-muted);
  font-size: 10px;
  min-width: 0;
}

.target-path span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.target-warning {
  display: flex;
  align-items: flex-start;
  gap: 7px;
  margin-top: 10px;
  padding: 8px 10px;
  border-radius: 8px;
  background: color-mix(in srgb, #e8a33d 10%, transparent);
  color: color-mix(in srgb, #a56a10 80%, var(--text-primary));
  font-size: 10px;
  line-height: 1.6;
}

.version-head {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 12px;
  margin-top: 2px;
}

.version-count {
  color: var(--text-muted);
  font-size: 10px;
}

.game-filter {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}

.game-chip {
  height: 26px;
  padding: 0 9px;
  border: 0;
  border-radius: 7px;
  background: transparent;
  color: var(--text-muted);
  font-size: 10.5px;
  cursor: pointer;
}

.game-chip:hover {
  color: var(--text-primary);
  background: var(--bg-hover);
}

.game-chip.active {
  color: var(--accent);
  font-weight: 600;
  box-shadow: inset 0 -2px 0 var(--accent);
}

.version-list {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.version-row {
  display: flex;
  align-items: center;
  gap: 11px;
  width: 100%;
  padding: 10px 12px;
  border: 1px solid transparent;
  border-radius: 10px;
  background: transparent;
  text-align: left;
  cursor: pointer;
}

.version-row:hover {
  background: var(--bg-hover);
}

.version-row.selected {
  border-color: color-mix(in srgb, var(--accent) 20%, var(--border-subtle));
  background: color-mix(in srgb, var(--accent) 4%, transparent);
}

.version-check {
  flex-shrink: 0;
  color: var(--text-muted);
}

.version-row.selected .version-check {
  color: var(--accent);
}

.version-copy {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.version-copy strong {
  color: var(--text-primary);
  font-size: 12.5px;
}

.version-meta {
  color: var(--text-secondary);
  font-size: 10px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.version-sub {
  color: var(--text-muted);
  font-size: 9.5px;
}

.version-downloads {
  flex-shrink: 0;
  color: var(--text-muted);
  font-size: 9.5px;
}

.version-loading {
  display: flex;
  flex-direction: column;
  gap: 9px;
  padding: 18px 12px;
}

.version-empty {
  padding: 22px;
  text-align: center;
  color: var(--text-muted);
  font-size: 11px;
}

.install-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 13px 24px;
  border-top: 1px solid var(--border-subtle);
  background: color-mix(in srgb, var(--bg-card-solid) 92%, transparent);
}

.footer-path {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
  color: var(--text-muted);
  font-size: 9.5px;
}

.footer-path strong {
  color: var(--text-secondary);
  font-size: 10px;
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.install-dialog-enter-active,
.install-dialog-leave-active {
  transition:
    opacity 0.2s ease,
    transform 0.26s cubic-bezier(0.22, 1, 0.36, 1);
}

.install-dialog-enter-from,
.install-dialog-leave-to {
  opacity: 0;
  transform: translateY(14px) scale(0.985);
}

@media (max-width: 820px) {
  .install-overlay {
    padding: 12px;
  }

  .install-dialog {
    width: calc(100vw - 24px);
    height: calc(100vh - 24px);
  }

  .install-header {
    padding: 16px 16px 12px;
  }

  .install-body {
    padding: 12px 16px 18px;
  }

  .install-footer {
    padding: 11px 16px;
  }

  .target-head {
    flex-direction: column;
    gap: 10px;
  }

  .install-footer {
    flex-direction: column;
    align-items: stretch;
  }
}
</style>
