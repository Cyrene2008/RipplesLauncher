<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { open } from '@tauri-apps/plugin-dialog'
import {
  FluentButton,
  FluentCard,
  FluentEmptyState,
  FluentIcon,
  FluentInfoBar,
  FluentComboBox,
  FluentTextBox,
} from 'vue-fluent-widgets'
import SegmentedControl from '@/components/SegmentedControl.vue'
import { bridge, isTauri } from '@/lib/bridge'
import { useAppStore } from '@/stores/app'
import { useSettingsStore } from '@/stores/settings'
import { useTasksStore } from '@/stores/tasks'
import type { InstanceSummary } from '@/types'

const app = useAppStore()
const settings = useSettingsStore()
const tasks = useTasksStore()
const router = useRouter()
const route = useRoute()

type WorldFilter = 'all' | 'favorite' | 'hidden'

const search = ref('')
const filter = ref<WorldFilter>('all')
const folderFilter = ref('all')
const notice = ref<{
  severity: 'success' | 'warning' | 'error' | 'info'
  title: string
  message: string
} | null>(null)
const deleteArmedId = ref('')
const deletingId = ref('')
const archivePath = ref('')
const importing = ref(false)
const renamingId = ref('')
const renameValue = ref('')
let disarmTimer: number | undefined

const filterModel = computed({
  get: () => filter.value,
  set: (value: string) => {
    filter.value = value as WorldFilter
    deleteArmedId.value = ''
  },
})

const hiddenSet = computed(() => new Set(settings.hiddenInstances))
const favoriteSet = computed(() => new Set(settings.favoriteInstances))

function samePath(left: string, right: string): boolean {
  return left.replace(/[\\/]+$/, '').toLowerCase() === right.replace(/[\\/]+$/, '').toLowerCase()
}

function folderName(path: string): string {
  const parts = path.replace(/[\\/]+$/, '').split(/[\\/]/)
  return parts[parts.length - 1] || path
}

const folderRoots = computed(() => {
  const map = new Map<string, { path: string; count: number }>()
  for (const root of [settings.gameDirectory, ...settings.gameFolders]) {
    const path = root.trim().replace(/[\\/]+$/, '')
    if (!path) continue
    map.set(path.toLowerCase(), { path, count: 0 })
  }
  for (const item of app.instances) {
    const existing = map.get(item.gameDir.toLowerCase())
    if (existing) {
      existing.count += 1
    } else {
      map.set(item.gameDir.toLowerCase(), { path: item.gameDir, count: 1 })
    }
  }
  return [...map.values()].sort((left, right) => left.path.localeCompare(right.path))
})

const folderOptions = computed(() => [
  { label: `全部文件夹 · ${app.instances.length}`, value: 'all' },
  ...folderRoots.value.map((folder) => ({
    label: `${folderName(folder.path)} · ${folder.count}`,
    value: folder.path,
  })),
])

const activeFolderPath = computed(() => {
  if (folderFilter.value === 'all') return ''
  return folderRoots.value.find((folder) => samePath(folder.path, folderFilter.value))?.path ?? ''
})

async function addFolder(): Promise<void> {
  if (!isTauri()) {
    notice.value = {
      severity: 'info',
      title: '预览里请直接填路径',
      message: '桌面端才会打开文件夹选择器；现在可以在设置里填写游戏目录。',
    }
    return
  }
  try {
    const selected = await open({ directory: true, multiple: false, title: '添加游戏文件夹' })
    if (typeof selected !== 'string') return
    const normalized = selected.replace(/[\\/]+$/, '')
    if (!settings.gameFolders.some((folder) => samePath(folder, normalized))) {
      if (!settings.gameDirectory || !samePath(settings.gameDirectory, normalized)) {
        settings.gameFolders = [...settings.gameFolders, normalized]
      }
    }
    await app.refreshInstances()
    const match = app.instances.find((item) => samePath(item.gameDir, normalized))
    if (match) folderFilter.value = match.gameDir
    notice.value = {
      severity: 'success',
      title: '文件夹已经记住了',
      message: `${normalized} 会留在文件夹列表里；下次打开也能从下拉菜单切回来。`,
    }
  } catch (error) {
    notice.value = {
      severity: 'error',
      title: '没有打开文件夹选择器……',
      message: error instanceof Error ? error.message : String(error),
    }
  }
}

async function removeFolder(): Promise<void> {
  const path = activeFolderPath.value
  if (!path) return
  if (settings.gameDirectory && samePath(settings.gameDirectory, path)) {
    settings.gameDirectory = ''
  }
  settings.gameFolders = settings.gameFolders.filter((folder) => !samePath(folder, path))
  folderFilter.value = 'all'
  await app.refreshInstances()
  notice.value = {
    severity: 'info',
    title: '已经从列表里移出了',
    message: `${path} 的文件没有动；只是不再从它这里扫描世界。`,
  }
}

const counts = computed(() => {
  const hidden = hiddenSet.value
  const favorites = favoriteSet.value
  return {
    all: app.instances.filter((item) => !hidden.has(item.id)).length,
    favorite: app.instances.filter((item) => !hidden.has(item.id) && favorites.has(item.id)).length,
    hidden: app.instances.filter((item) => hidden.has(item.id)).length,
  }
})

const filterOptions = computed(() => [
  { label: `全部 ${counts.value.all}`, value: 'all' },
  { label: `收藏 ${counts.value.favorite}`, value: 'favorite' },
  { label: `藏起来 ${counts.value.hidden}`, value: 'hidden' },
])

const filtered = computed(() => {
  const hidden = hiddenSet.value
  const favorites = favoriteSet.value
  let list = app.instances

  if (filter.value === 'hidden') {
    list = list.filter((item) => hidden.has(item.id))
  } else {
    list = list.filter((item) => !hidden.has(item.id))
    if (filter.value === 'favorite') {
      list = list.filter((item) => favorites.has(item.id))
    }
  }

  if (folderFilter.value !== 'all') {
    list = list.filter((item) => samePath(item.gameDir, folderFilter.value))
  }

  const keyword = search.value.trim().toLowerCase()
  if (!keyword) return list
  return list.filter((item) =>
    [item.name, item.id, item.version, item.loader, item.gameDir]
      .join(' ')
      .toLowerCase()
      .includes(keyword),
  )
})

const emptyTitle = computed(() => {
  if (filter.value === 'favorite') return '收藏夹里还是空的……'
  if (filter.value === 'hidden') return '没有藏在角落里的世界'
  return app.loading ? '人家正在顺着目录找……' : '还没有找到世界呢'
})

const emptyDescription = computed(() => {
  if (filter.value === 'favorite') {
    return '在喜欢的世界旁边点一下星星，人家就会把它轻轻放进来。'
  }
  if (filter.value === 'hidden') {
    return '被藏起来的世界会安静地待在这里；想见它的时候，再点一次眼睛就好。'
  }
  return app.loading
    ? '给人家一点点时间，涟漪正在慢慢展开……'
    : '把一个已经安好的 .minecraft，或者装着世界的父目录填到上面，再点「就这里，找找看」，好吗？'
})

function relativeTime(seconds: number): string {
  if (!seconds) return '还没有启动记录'
  const diff = Math.max(0, Date.now() / 1000 - seconds)
  if (diff < 60) return '刚刚'
  if (diff < 3600) return `${Math.floor(diff / 60)} 分钟前`
  if (diff < 86400) return `${Math.floor(diff / 3600)} 小时前`
  return `${Math.floor(diff / 86400)} 天前`
}

function openDetail(instance: InstanceSummary): void {
  void router.push({ name: 'instance-detail', params: { id: instance.id } })
}

function reveal(instance: InstanceSummary): void {
  void bridge.revealPath(instance.gameDir)
}

async function scan(): Promise<void> {
  if (app.loading) return
  const task = tasks.create('扫描本地世界', '顺着目录找一找', ['找目录', '读版本', '数模组'])
  tasks.setStep(task.id, 0, 'running')
  await app.refreshInstances()
  if (app.lastError) {
    tasks.fail(task.id, app.lastError)
    return
  }
  tasks.setStep(task.id, 0, 'done')
  tasks.setStep(task.id, 1, 'done')
  tasks.setStep(task.id, 2, 'done')
  tasks.complete(task.id)
}

async function pickArchive(): Promise<void> {
  if (!isTauri()) {
    notice.value = {
      severity: 'info',
      title: '预览里请手动填路径',
      message: '桌面端才会打开文件选择器……现在可以直接把整合包路径粘进来。',
    }
    return
  }
  try {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [{ name: '整合包', extensions: ['zip', 'mrpack'] }],
    })
    if (typeof selected === 'string') {
      archivePath.value = selected
    }
  } catch (error) {
    notice.value = {
      severity: 'error',
      title: '没有打开文件选择器……',
      message: error instanceof Error ? error.message : String(error),
    }
  }
}

async function importModpack(): Promise<void> {  if (importing.value) return
  const archive = archivePath.value.trim()
  if (!archive) {
    notice.value = {
      severity: 'info',
      title: '还没有选整合包呢',
      message: '先选一个 .zip 或 .mrpack，人家再替你解开。',
    }
    return
  }
  const gameDir =
    activeFolderPath.value ||
    settings.gameDirectory.trim() ||
    app.activeInstance?.contentDir ||
    app.activeInstance?.gameDir ||
    ''
  if (!gameDir) {
    notice.value = {
      severity: 'warning',
      title: '先告诉人家世界住在哪里',
      message: '去「习惯」里填一个游戏目录，再回来导入，好吗？',
    }
    return
  }

  const task = tasks.create(
    '解开一个本地整合包',
    '只解开包里的文件，不会下载任何内容',
    ['读取压缩包', '解开 overrides', '写缺文件清单'],
  )
  tasks.setStep(task.id, 0, 'running')
  importing.value = true
  notice.value = null
  try {
    const result = await bridge.importModpack(gameDir, archive)
    tasks.setStep(task.id, 0, 'done')
    tasks.setStep(task.id, 1, 'done')
    tasks.setStep(task.id, 2, 'done')
    tasks.complete(task.id)
    notice.value = {
      severity: 'success',
      title: '整合包已经解开',
      message:
        result.missing.length > 0
          ? `新世界「${result.name}」在 ${result.targetDir}。还缺 ${result.missing.length} 个文件，清单在 ${result.reportPath}。`
          : `新世界「${result.name}」在 ${result.targetDir}，包里的文件都齐了。`,
    }
    archivePath.value = ''
    await app.refreshInstances()
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    tasks.fail(task.id, message)
    notice.value = {
      severity: 'error',
      title: '这个整合包没有解开……',
      message,
    }
  } finally {
    importing.value = false
  }
}

function isFavorite(id: string): boolean {
  return favoriteSet.value.has(id)
}

function consumeImportQuery(): void {
  const pending = route.query.import
  if (typeof pending === 'string' && pending.trim()) {
    archivePath.value = pending
    void router.replace({ query: { ...route.query, import: undefined } })
  }
}

function startRename(instance: InstanceSummary): void {
  renamingId.value = instance.id
  renameValue.value = instance.name
}

function commitRename(instance: InstanceSummary): void {
  if (renamingId.value !== instance.id) return
  const next = renameValue.value.trim()
  if (next) {
    settings.instanceAliases[instance.id] = next
    instance.name = next
  } else {
    delete settings.instanceAliases[instance.id]
    instance.name = instance.id
  }
  renamingId.value = ''
}

function cancelRename(): void {
  renamingId.value = ''
}

onMounted(consumeImportQuery)
watch(() => route.query.import, consumeImportQuery)

function isHidden(id: string): boolean {
  return hiddenSet.value.has(id)
}

function toggleFavorite(instance: InstanceSummary): void {
  const index = settings.favoriteInstances.indexOf(instance.id)
  if (index >= 0) {
    settings.favoriteInstances.splice(index, 1)
  } else {
    settings.favoriteInstances.push(instance.id)
  }
}

function toggleHidden(instance: InstanceSummary): void {
  const index = settings.hiddenInstances.indexOf(instance.id)
  if (index >= 0) {
    settings.hiddenInstances.splice(index, 1)
    notice.value = {
      severity: 'info',
      title: '又把它请出来了',
      message: '它回到世界列表里啦。',
    }
  } else {
    settings.hiddenInstances.push(instance.id)
    notice.value = {
      severity: 'info',
      title: '已经藏好了',
      message: '想再见它的时候，切到「藏起来」就能找到。',
    }
  }
  deleteArmedId.value = ''
}

function armDelete(instance: InstanceSummary): void {
  if (deletingId.value) return
  if (deleteArmedId.value === instance.id) {
    void doDelete(instance)
    return
  }
  deleteArmedId.value = instance.id
  if (disarmTimer) window.clearTimeout(disarmTimer)
  disarmTimer = window.setTimeout(() => {
    if (deleteArmedId.value === instance.id) deleteArmedId.value = ''
  }, 3200)
}

async function doDelete(instance: InstanceSummary): Promise<void> {
  deleteArmedId.value = ''
  deletingId.value = instance.id
  notice.value = null
  const task = tasks.create(
    `把 ${instance.name} 放进回收站`,
    '先放进回收站，想找的时候还能找回来',
    ['检查路径', '放进回收站', '刷新列表'],
  )
  tasks.setStep(task.id, 0, 'running')
  try {
    if (!isTauri()) {
      tasks.setStep(task.id, 0, 'done')
      tasks.setStep(task.id, 1, 'done')
      tasks.setStep(task.id, 2, 'done')
      tasks.complete(task.id)
      notice.value = {
        severity: 'info',
        title: '预览里先不删',
        message: '桌面端才会把它轻轻放进回收站……现在只是看一看。',
      }
      return
    }
    await bridge.deleteInstance(instance.gameDir, instance.id)
    tasks.setStep(task.id, 0, 'done')
    tasks.setStep(task.id, 1, 'done')
    tasks.setStep(task.id, 2, 'done')
    tasks.complete(task.id)
    notice.value = {
      severity: 'success',
      title: '已经放进回收站了',
      message: `${instance.name} 已经不在列表里了。想找它的话，去回收站看看，好吗？`,
    }
    await app.refreshInstances()
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    tasks.fail(task.id, message)
    notice.value = {
      severity: 'error',
      title: '没有放进回收站……',
      message,
    }
  } finally {
    deletingId.value = ''
  }
}
</script>

<template>
  <div class="page page-narrow">
    <div class="page-heading">
      <div>
        <h1>世界</h1>
        <p>这里只整理你电脑上已经存在的世界。人家不会替你下载任何游戏内容，也不会悄悄替换它们。</p>
      </div>
      <div class="page-heading-actions">
        <FluentButton variant="secondary" @click="scan">
          <FluentIcon icon="arrow-clockwise-20-regular" :width="16" />
          再找一遍
        </FluentButton>
        <FluentButton variant="primary" @click="scan">
          <FluentIcon icon="search-20-regular" :width="16" />
          找找看
        </FluentButton>
      </div>
    </div>

    <FluentInfoBar
      v-if="app.lastError"
      severity="error"
      title="有几页翻不过去……"
      :message="app.lastError"
      :closable="false"
      class="list-alert"
    />

    <FluentInfoBar
      v-if="notice"
      :severity="notice.severity"
      :title="notice.title"
      :message="notice.message"
      :closable="true"
      class="list-alert"
      @close="notice = null"
    />

    <FluentCard class="scan-card">
      <div class="scan-copy">
        <div class="scan-title">
          <FluentIcon icon="folder-open-20-regular" :width="18" />
          世界住在哪里？
        </div>
        <p>
          留空的话，人家会去 <span class="rl-mono">%APPDATA%\.minecraft</span> 和用户目录下轻轻找一找。
          你也可以填一个装着许多世界的父目录。
        </p>
      </div>
      <div class="scan-actions">
        <FluentTextBox
          v-model="settings.gameDirectory"
          placeholder="例如 D:\Minecraft\.minecraft"
          clearable
          class="scan-input"
        />
        <FluentButton variant="secondary" @click="scan">就这里，找找看</FluentButton>
      </div>
    </FluentCard>

    <FluentCard class="scan-card import-card">
      <div class="scan-copy">
        <div class="scan-title">
          <FluentIcon icon="arrow-upload-20-regular" :width="18" />
          导入本地整合包
        </div>
        <p>
          选一个 <span class="rl-mono">.zip</span> 或 <span class="rl-mono">.mrpack</span>，
          人家只解开包里的 overrides；缺什么会列清单，不会替你下载。
        </p>
      </div>
      <div class="scan-actions">
        <FluentTextBox
          v-model="archivePath"
          placeholder="整合包路径，例如 D:\Packs\MyPack.mrpack"
          clearable
          class="scan-input"
        />
        <FluentButton variant="secondary" :disabled="importing" @click="pickArchive">
          选择文件
        </FluentButton>
        <FluentButton
          variant="primary"
          :disabled="importing || !archivePath.trim()"
          @click="importModpack"
        >
          {{ importing ? '正在解开……' : '导入' }}
        </FluentButton>
      </div>
    </FluentCard>

    <div class="folder-bar">
      <div class="folder-picker">
        <span class="folder-label">游戏文件夹</span>
        <FluentComboBox
          v-model="folderFilter"
          :items="folderOptions"
          class="folder-select"
          aria-label="游戏文件夹"
        />
        <span v-if="activeFolderPath" class="folder-path rl-mono" :title="activeFolderPath">
          {{ activeFolderPath }}
        </span>
      </div>
      <div class="folder-actions">
        <FluentButton variant="secondary" size="sm" @click="addFolder">
          <FluentIcon icon="folder-add-20-regular" :width="15" />
          添加文件夹
        </FluentButton>
        <FluentButton
          v-if="folderFilter !== 'all'"
          variant="subtle"
          size="sm"
          @click="removeFolder"
        >
          移出列表
        </FluentButton>
      </div>
    </div>

    <div class="toolbar">
      <FluentTextBox
        v-model="search"
        placeholder="想找哪个世界呢？"
        clearable
        class="search-box"
      >
        <template #prefix>
          <FluentIcon icon="search-20-regular" :width="15" />
        </template>
      </FluentTextBox>
      <span class="result-count">{{ filtered.length }} 个世界</span>
    </div>

    <div class="filter-row">
      <SegmentedControl v-model="filterModel" :items="filterOptions" aria-label="实例筛选" />
      <span class="filter-hint">藏起来的世界，要在这里才看得见。</span>
    </div>

    <div v-if="filtered.length" class="instance-list">
      <FluentCard
        v-for="instance in filtered"
        :key="instance.id"
        class="instance-card"
        hoverable
        @click="openDetail(instance)"
      >
        <div class="instance-accent" />
        <div class="instance-icon">
          <FluentIcon icon="layer-20-regular" :width="22" />
        </div>

        <div class="instance-main">
          <div class="instance-title-row">
            <input
              v-if="renamingId === instance.id"
              v-model="renameValue"
              class="rename-input"
              maxlength="80"
              @click.stop
              @keyup.enter="commitRename(instance)"
              @keyup.esc="cancelRename"
              @blur="commitRename(instance)"
            />
            <h2 v-else>{{ instance.name }}</h2>
            <button
              class="icon-action title-edit"
              type="button"
              title="改显示名（不动文件夹）"
              @click.stop="startRename(instance)"
            >
              <FluentIcon icon="edit-20-regular" :width="14" />
            </button>
            <span class="rl-chip accent">{{ instance.loader }}</span>
            <span class="rl-chip">Java {{ instance.javaVersion }}+</span>
            <span v-if="instance.isolated" class="rl-chip">版本隔离</span>
            <span v-if="!instance.hasAssets" class="rl-chip warn">少了资源索引</span>
          </div>
          <div class="instance-sub">
            <span>{{ instance.version }}</span>
            <span class="dot-sep">·</span>
            <span>{{ instance.modCount }} 个模组</span>
            <span class="dot-sep">·</span>
            <span>{{ instance.resourcePackCount }} 个资源包</span>
            <span class="dot-sep">·</span>
            <span>{{ instance.saveCount }} 个存档</span>
          </div>
          <div class="instance-path rl-mono">{{ instance.contentDir || instance.gameDir }}</div>
        </div>

        <div class="instance-meta">
          <span class="meta-time">{{ relativeTime(instance.lastLaunched) }}</span>
          <div class="instance-actions" @click.stop>
            <button
              class="icon-action"
              :class="{ active: isFavorite(instance.id) }"
              type="button"
              :title="isFavorite(instance.id) ? '从收藏里取出来' : '放进收藏'"
              @click="toggleFavorite(instance)"
            >
              <FluentIcon
                :icon="isFavorite(instance.id) ? 'star-20-filled' : 'star-20-regular'"
                :width="16"
              />
            </button>
            <button
              class="icon-action"
              type="button"
              :title="isHidden(instance.id) ? '把它请出来' : '先藏起来'"
              @click="toggleHidden(instance)"
            >
              <FluentIcon
                :icon="isHidden(instance.id) ? 'eye-20-regular' : 'eye-off-20-regular'"
                :width="16"
              />
            </button>
            <button
              class="icon-action"
              type="button"
              title="打开目录"
              @click="reveal(instance)"
            >
              <FluentIcon icon="folder-20-regular" :width="16" />
            </button>
            <button
              class="icon-action danger"
              :class="{ armed: deleteArmedId === instance.id }"
              type="button"
              :title="deleteArmedId === instance.id ? '再点一次，放进回收站' : '放进回收站'"
              :disabled="deletingId === instance.id"
              @click="armDelete(instance)"
            >
              <FluentIcon
                :icon="deletingId === instance.id ? 'arrow-clockwise-20-regular' : 'delete-20-regular'"
                :class="{ spin: deletingId === instance.id }"
                :width="16"
              />
            </button>
            <button class="icon-action" type="button" title="查看详情" @click="openDetail(instance)">
              <FluentIcon icon="chevron-right-20-regular" :width="17" />
            </button>
          </div>
        </div>
      </FluentCard>
    </div>

    <FluentCard v-else class="empty-card">
      <FluentEmptyState
        icon="apps-list-20-regular"
        :title="emptyTitle"
        :description="emptyDescription"
      />
      <div class="empty-actions">
        <FluentButton variant="primary" @click="scan">再找一遍</FluentButton>
        <FluentButton variant="secondary" @click="router.push('/settings')">去习惯里看看</FluentButton>
      </div>
    </FluentCard>

    <div class="list-footnote">
      <FluentIcon icon="info-20-regular" :width="15" />
      涟漪不会替你带来游戏本体、模组、材质、光影、数据包或整合包……这里的每一页，都是从你自己的磁盘里轻轻翻出来的。
      删除的世界会先放进回收站，想找的时候还能找回来。
    </div>
  </div>
</template>

<style scoped>
.list-alert {
  margin-bottom: 14px;
}

.scan-card {
  padding: 0;
}

.import-card {
  margin-top: 12px;
}

.scan-card :deep(.fluent-card-content) {
  display: flex;
  align-items: flex-end;
  gap: 18px;
  padding: 18px 20px;
}

.scan-copy {
  flex: 0 0 40%;
  min-width: 0;
}

.scan-title {
  display: flex;
  align-items: center;
  gap: 7px;
  font-size: 13px;
  font-weight: 600;
  color: var(--text-primary);
}

.scan-copy p {
  margin-top: 6px;
  font-size: 11.5px;
  line-height: 1.7;
  color: var(--text-muted);
}

.scan-actions {
  flex: 1;
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
}

.scan-input {
  flex: 1;
  min-width: 0;
}

.folder-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  margin: 16px 0 2px;
  padding: 10px 14px;
  border: 1px solid var(--border-subtle);
  border-radius: 12px;
  background: color-mix(in srgb, var(--bg-card-solid) 58%, transparent);
}

.folder-picker {
  display: flex;
  align-items: center;
  gap: 9px;
  min-width: 0;
  flex: 1;
}

.folder-label {
  flex-shrink: 0;
  color: var(--text-muted);
  font-size: 10px;
  font-weight: 600;
}

.folder-select {
  width: min(260px, 40%);
  flex-shrink: 0;
}

.folder-path {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text-muted);
  font-size: 9.5px;
}

.folder-actions {
  display: flex;
  align-items: center;
  gap: 7px;
  flex-shrink: 0;
}

.toolbar {
  display: flex;
  align-items: center;
  gap: 12px;
  margin: 18px 0 12px;
}

.search-box {
  width: 340px;
}

.result-count {
  font-size: 11.5px;
  color: var(--text-muted);
}

.filter-row {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 12px;
  flex-wrap: wrap;
}

.filter-hint {
  font-size: 10.5px;
  color: var(--text-muted);
}

.instance-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.instance-card {
  position: relative;
  cursor: pointer;
  overflow: hidden;
  padding: 0;
  transition: transform 0.18s ease, box-shadow 0.18s ease, border-color 0.18s ease;
}

.instance-card :deep(.fluent-card-content) {
  display: flex;
  align-items: center;
  gap: 16px;
  min-width: 0;
  padding: 16px 18px 16px 22px;
}

.instance-card:hover {
  transform: translateY(-1px);
  border-color: color-mix(in srgb, var(--accent) 28%, var(--border-strong));
  box-shadow: var(--shadow-8);
}

.instance-accent {
  position: absolute;
  left: 0;
  top: 0;
  bottom: 0;
  width: 3px;
  background: linear-gradient(180deg, var(--accent), color-mix(in srgb, var(--rl-pink) 70%, var(--accent)));
  opacity: 0.85;
}

.instance-icon {
  width: 46px;
  height: 46px;
  border-radius: 13px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: var(--rl-accent-soft);
  color: var(--accent);
  flex-shrink: 0;
}

.instance-main {
  flex: 1;
  min-width: 0;
}

.instance-title-row {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.instance-title-row h2 {
  font-size: 15px;
  font-weight: 600;
  color: var(--text-primary);
}

.rename-input {
  width: 190px;
  height: 26px;
  padding: 0 7px;
  border: 1px solid color-mix(in srgb, var(--accent) 30%, var(--border-strong));
  border-radius: 6px;
  background: var(--bg-card-solid);
  color: var(--text-primary);
  font-size: 14px;
  font-weight: 600;
  outline: none;
}

.title-edit {
  width: 24px;
  height: 24px;
  color: var(--text-muted);
  opacity: 0.65;
}

.title-edit:hover {
  opacity: 1;
}

.rl-chip.warn {
  border-color: rgba(232, 163, 61, 0.4);
  background: rgba(232, 163, 61, 0.12);
  color: #c78322;
}

.instance-sub {
  display: flex;
  align-items: center;
  gap: 7px;
  margin-top: 4px;
  font-size: 11.5px;
  color: var(--text-muted);
  flex-wrap: wrap;
}

.dot-sep {
  opacity: 0.45;
}

.instance-path {
  margin-top: 6px;
  font-size: 10.5px;
  color: var(--text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  opacity: 0.8;
}

.instance-meta {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 8px;
  flex-shrink: 0;
}

.meta-time {
  font-size: 10.5px;
  color: var(--text-muted);
}

.instance-actions {
  display: flex;
  gap: 2px;
  flex-wrap: wrap;
  justify-content: flex-end;
}

.icon-action {
  width: 30px;
  height: 30px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 1px solid transparent;
  border-radius: 8px;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
  transition: background 0.15s ease, color 0.15s ease, border-color 0.15s ease;
}

.icon-action:hover:not(:disabled) {
  background: var(--bg-hover);
  border-color: var(--border-subtle);
  color: var(--accent);
}

.icon-action.active {
  color: var(--accent);
  background: var(--rl-accent-soft);
  border-color: color-mix(in srgb, var(--accent) 18%, transparent);
}

.icon-action.danger:hover:not(:disabled) {
  color: #c42b1c;
  background: rgba(196, 43, 28, 0.07);
  border-color: rgba(196, 43, 28, 0.16);
}

.icon-action.armed {
  color: #fff;
  background: #c42b1c;
  border-color: #c42b1c;
}

.icon-action:disabled {
  opacity: 0.5;
  cursor: wait;
}

.spin {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

.empty-card {
  padding: 18px;
}

.empty-actions {
  display: flex;
  justify-content: center;
  gap: 10px;
  padding-bottom: 24px;
}

.list-footnote {
  display: flex;
  align-items: flex-start;
  gap: 7px;
  margin-top: 18px;
  color: var(--text-muted);
  font-size: 11px;
  line-height: 1.7;
}

@media (max-width: 980px) {
  .scan-card :deep(.fluent-card-content) {
    flex-direction: column;
    align-items: stretch;
  }

  .scan-copy {
    flex-basis: auto;
  }

  .scan-actions {
    flex-direction: column;
    align-items: stretch;
  }

  .search-box {
    width: 100%;
  }

  .toolbar {
    align-items: stretch;
    flex-direction: column;
  }
}

@media (max-width: 720px) {
  .instance-card :deep(.fluent-card-content) {
    flex-wrap: wrap;
  }

  .instance-meta {
    width: 100%;
    flex-direction: row;
    align-items: center;
    justify-content: space-between;
    padding-left: 62px;
  }
}

@media (max-width: 900px) {
  .folder-bar {
    flex-direction: column;
    align-items: stretch;
  }

  .folder-picker {
    flex-wrap: wrap;
  }

  .folder-select {
    width: 100%;
  }

  .folder-path {
    width: 100%;
  }
}
</style>

