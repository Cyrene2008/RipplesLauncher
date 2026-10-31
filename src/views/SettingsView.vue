<script setup lang="ts">
import { computed, ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import {
  FluentButton,
  FluentComboBox,
  FluentIcon,
  FluentInfoBar,
  FluentSettingsCard,
  FluentSlider,
  FluentTextBox,
  FluentToggleSwitch,
} from 'vue-fluent-widgets'
import SegmentedControl from '@/components/SegmentedControl.vue'
import { isTauri } from '@/lib/bridge'
import { useAppStore } from '@/stores/app'
import { useSettingsStore } from '@/stores/settings'
import type { MaterialMode, ThemeMode, UpdateChannel } from '@/stores/settings'

const app = useAppStore()
const settings = useSettingsStore()

const props = defineProps<{
  section: 'launch' | 'personalize' | 'others'
}>()

const resetDone = ref(false)
const newFolder = ref('')
const mediaNotice = ref('')

const sectionTitle = computed(() => {
  if (props.section === 'personalize') return '个性化'
  if (props.section === 'others') return '其他'
  return '启动'
})

const sectionLead = computed(() => {
  if (props.section === 'personalize') return '让涟漪的颜色、背景和声音更像你。'
  if (props.section === 'others') return '更新、目录、托盘和一些安静的小开关。'
  return 'Java、内存和出发前的准备。'
})

const theme = computed({
  get: () => settings.theme,
  set: (value: string) => {
    settings.theme = value as ThemeMode
  },
})

const material = computed({
  get: () => settings.material,
  set: (value: string) => {
    settings.material = value as MaterialMode
  },
})

const updateChannel = computed({
  get: () => settings.updateChannel,
  set: (value: string) => {
    settings.updateChannel = value as UpdateChannel
  },
})

const themeOptions = [
  { label: '跟随系统', value: 'system' },
  { label: '浅色', value: 'light' },
  { label: '深色', value: 'dark' },
]

const materialOptions = [
  { label: '云母 · 轻轻的雾', value: 'mica' },
  { label: '亚克力 · 更透明的光', value: 'acrylic' },
  { label: '纯色 · 安静一点', value: 'solid' },
]

const channelOptions = [
  { label: '稳稳地走', value: 'stable' },
  { label: '偶尔尝鲜', value: 'beta' },
  { label: '走进未完成的路', value: 'dev' },
]

const downloadThreadsModel = computed({
  get: () => String(settings.downloadThreads),
  set: (value: string) => {
    settings.downloadThreads = Number(value) || 8
  },
})

const modFileNameModel = computed({
  get: () => settings.modFileNameStyle,
  set: (value: string) => {
    settings.modFileNameStyle = value as typeof settings.modFileNameStyle
  },
})

const downloadThreadOptions = [4, 8, 16, 32, 64].map((value) => ({
  label: `${value} 线程${value >= 32 ? ' · 比较激进' : ''}`,
  value: String(value),
}))

const modFileNameOptions = [
  { label: '中文名-版本.jar', value: 'name-version' },
  { label: '【中文名】原文件名.jar', value: 'brackets' },
  { label: '中文名.jar', value: 'plain' },
  { label: '保留原文件名', value: 'keep' },
]

const accentOptions = ['#e85d9e', '#d95f8f', '#c77dff', '#7c9cff', '#4fbfa8', '#e8a33d']

const javaOptions = computed(() => [
  {
    label: '让人家自己挑一个',
    value: '',
  },
  ...app.javaList.map((java) => ({
    label: `Java ${java.major} · ${java.vendor}`,
    value: java.path,
  })),
])

const memoryLabel = computed(() => `${Math.round(settings.memoryMb / 1024)} GB`)

function chooseAccent(color: string): void {
  settings.accentColor = color
}

function resetAll(): void {
  settings.reset()
  resetDone.value = true
  window.setTimeout(() => {
    resetDone.value = false
  }, 2200)
}

function scanNow(): void {
  void app.refreshInstances()
}

function addFolder(): void {
  const folder = newFolder.value.trim()
  if (!folder) return
  if (!settings.gameFolders.includes(folder)) {
    settings.gameFolders.push(folder)
  }
  newFolder.value = ''
  void app.refreshInstances()
}

function removeFolder(index: number): void {
  settings.gameFolders.splice(index, 1)
  void app.refreshInstances()
}

async function pickBackground(): Promise<void> {
  if (!isTauri()) {
    mediaNotice.value = '桌面端才会打开文件选择器；预览里可以直接填图片 URL。'
    return
  }
  try {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [{ name: '图片', extensions: ['png', 'jpg', 'jpeg', 'webp', 'bmp'] }],
    })
    if (typeof selected === 'string') {
      settings.backgroundImage = selected
    }
  } catch (error) {
    mediaNotice.value = error instanceof Error ? error.message : String(error)
  }
}

async function pickMusic(): Promise<void> {
  if (!isTauri()) {
    mediaNotice.value = '桌面端才会打开文件选择器；预览里可以直接填音乐 URL。'
    return
  }
  try {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [{ name: '音乐', extensions: ['mp3', 'flac', 'wav', 'ogg', 'm4a'] }],
    })
    if (typeof selected === 'string') {
      settings.musicPath = selected
    }
  } catch (error) {
    mediaNotice.value = error instanceof Error ? error.message : String(error)
  }
}

function findJava(): void {
  void app.detectJava()
}
</script>

<template>
  <div class="settings-content page page-narrow">
    <div class="page-heading">
      <div>
        <h1>{{ sectionTitle }}</h1>
        <p>{{ sectionLead }}</p>
      </div>
      <div v-if="section === 'others'" class="page-heading-actions">
        <FluentButton variant="secondary" @click="resetAll">
          <FluentIcon icon="arrow-counterclockwise-20-regular" :width="16" />
          把一切恢复原样
        </FluentButton>
      </div>
    </div>

    <FluentInfoBar
      v-if="resetDone"
      severity="success"
      title="已经回到最初的样子了"
      message="如果哪里还不顺眼，再慢慢告诉人家就好。"
      :closable="false"
      class="settings-alert"
    />

    <FluentInfoBar
      v-if="mediaNotice"
      severity="info"
      title="人家想帮你挑一个"
      :message="mediaNotice"
      :closable="true"
      class="settings-alert"
      @close="mediaNotice = ''"
    />

    <template v-if="section === 'personalize'">
    <div id="settings-appearance" class="section-title">光的形状</div>

    <div class="settings-grid">
      <FluentSettingsCard
        title="想让世界亮一点，还是暗一点？"
        description="人家会跟着你的选择，换一身合适的颜色。"
        icon="weather-sunny-20-regular"
      >
        <SegmentedControl v-model="theme" :items="themeOptions" aria-label="主题" />
      </FluentSettingsCard>

      <FluentSettingsCard
        title="点缀色"
        description="挑一抹你喜欢的颜色，让人家的涟漪靠近它。"
        icon="color-20-regular"
      >
        <div class="accent-row">
          <button
            v-for="color in accentOptions"
            :key="color"
            type="button"
            class="accent-swatch"
            :class="{ selected: settings.accentColor === color }"
            :style="{ background: color }"
            :aria-label="`把点缀色换成 ${color}`"
            @click="chooseAccent(color)"
          >
            <FluentIcon
              v-if="settings.accentColor === color"
              icon="checkmark-16-regular"
              :width="14"
            />
          </button>
          <FluentTextBox
            v-model="settings.accentColor"
            placeholder="#4f8cff"
            class="accent-input"
          />
        </div>
      </FluentSettingsCard>
    </div>

    <FluentSettingsCard
      title="材质"
      description="喜欢更轻的雾，还是更安静的纸？"
      icon="layer-20-regular"
      class="full-card"
    >
      <FluentComboBox v-model="material" :items="materialOptions" />
    </FluentSettingsCard>

    <div id="settings-media" class="section-title">世界的样子与声音</div>

    <FluentSettingsCard
      title="背景图"
      description="从本机挑一张图片；下面的“窗口不透明度”会让背景层一起变淡，内容卡片仍然清晰。"
      icon="image-20-regular"
      class="full-card"
    >
      <div class="inline-control">
        <FluentTextBox
          v-model="settings.backgroundImage"
          placeholder="图片路径，或 https:// / data: URL"
          clearable
          class="grow"
        />
        <FluentButton variant="secondary" @click="pickBackground">选择图片</FluentButton>
        <FluentButton variant="subtle" @click="settings.backgroundImage = ''">清空</FluentButton>
      </div>
      <div class="media-sliders">
        <div class="media-slider">
          <span>窗口不透明度</span>
          <FluentSlider
            v-model="settings.backgroundOpacity"
            :min="0"
            :max="100"
            :step="1"
            :show-value="false"
            class="grow"
          />
          <strong>{{ settings.backgroundOpacity }}%</strong>
        </div>
        <div class="media-slider">
          <span>模糊</span>
          <FluentSlider
            v-model="settings.backgroundBlur"
            :min="0"
            :max="24"
            :step="1"
            :show-value="false"
            class="grow"
          />
          <strong>{{ settings.backgroundBlur }}px</strong>
        </div>
      </div>
    </FluentSettingsCard>

    <FluentSettingsCard
      title="背景音乐"
      description="本地音乐，只在这里播放；不会上传，也不会随启动器更新。"
      icon="music-note-2-20-regular"
      class="full-card"
    >
      <div class="inline-control">
        <FluentTextBox
          v-model="settings.musicPath"
          placeholder="留空使用内置 loop.wav；也可以填自定义路径"
          clearable
          class="grow"
        />
        <FluentButton variant="secondary" @click="pickMusic">选择音乐</FluentButton>
        <FluentButton variant="subtle" @click="settings.musicPath = ''">恢复内置</FluentButton>
      </div>
      <p v-if="!settings.musicPath" class="music-builtin-note">
        内置曲目「loop」会随启动器一起打包，不能删除；想换歌就选自己的文件。
      </p>
      <div class="media-sliders">
        <div class="media-slider">
          <span>音量</span>
          <FluentSlider
            v-model="settings.musicVolume"
            :min="0"
            :max="100"
            :step="1"
            :show-value="false"
            class="grow"
          />
          <strong>{{ settings.musicVolume }}%</strong>
        </div>
      </div>
      <div class="media-toggles">
        <FluentToggleSwitch
          v-model="settings.musicEnabled"
          label="启动器在前台时播放背景音乐"
        />
        <FluentToggleSwitch v-model="settings.musicLoop" label="循环播放" />
      </div>
    </FluentSettingsCard>

    </template>

    <template v-if="section === 'launch'">
    <div id="settings-keys" class="section-title">门的钥匙</div>

    <div class="settings-grid">
      <FluentSettingsCard
        title="Java 钥匙"
        description="人家只认识你本机上的 Java，不会替你带来新的。"
        icon="code-20-regular"
      >
        <div class="inline-control">
          <FluentComboBox
            v-model="settings.javaPath"
            :items="javaOptions"
            placeholder="让人家自己挑一个"
            class="grow"
          />
          <FluentButton variant="secondary" @click="findJava">再找找看</FluentButton>
        </div>
      </FluentSettingsCard>

      <FluentSettingsCard
        title="世界住在哪里？"
        description="留空的话，人家会去常见的地方轻轻找一找。"
        icon="folder-open-20-regular"
      >
        <div class="inline-control">
          <FluentTextBox
            v-model="settings.gameDirectory"
            placeholder="例如 D:\Minecraft\.minecraft"
            clearable
            class="grow"
          />
          <FluentButton variant="secondary" @click="scanNow">去找找看</FluentButton>
        </div>
      </FluentSettingsCard>
    </div>

    <FluentSettingsCard
      title="还有别的世界目录吗？"
      description="可以加上更多 .minecraft 或实例父目录；扫描时人家会一起去看。"
      icon="folder-20-regular"
      class="full-card"
    >
      <div v-if="settings.gameFolders.length" class="folder-list">
        <div v-for="(folder, index) in settings.gameFolders" :key="folder" class="folder-row">
          <span class="rl-mono folder-path">{{ folder }}</span>
          <button class="folder-remove" type="button" @click="removeFolder(index)">移出</button>
        </div>
      </div>
      <div class="inline-control">
        <FluentTextBox
          v-model="newFolder"
          placeholder="例如 D:\Minecraft\另一个目录"
          class="grow"
        />
        <FluentButton variant="secondary" @click="addFolder">加入</FluentButton>
      </div>
    </FluentSettingsCard>

    <FluentSettingsCard
      title="留给世界的内存"
      :description="
        settings.memoryAuto
          ? '启动前人家会先轻轻整理一下内存，再按当时剩下的空间自动分配。'
          : `现在是 ${memoryLabel}。太多会压到别的故事，太少又会让世界喘不过气。`
      "
      icon="ram-20-regular"
      class="full-card"
    >
      <FluentToggleSwitch
        v-model="settings.memoryAuto"
        label="自动分配（启动前先整理内存，再按剩余空间决定）"
      />
      <div v-if="!settings.memoryAuto" class="slider-row">
        <FluentSlider
          v-model="settings.memoryMb"
          :min="1024"
          :max="32768"
          :step="512"
          :show-value="false"
          class="grow"
        />
        <span class="memory-value">{{ memoryLabel }}</span>
      </div>
    </FluentSettingsCard>

    <FluentSettingsCard
      title="下载线程"
      description="多文件同时下载的并发数。单文件仍会按 CDN 的能力走；64 线程比较激进，可能被官方源限速。"
      icon="arrow-download-20-regular"
      class="full-card"
    >
      <FluentComboBox v-model="downloadThreadsModel" :items="downloadThreadOptions" />
    </FluentSettingsCard>

    <div id="settings-name" class="section-title">你的名字</div>

    <FluentSettingsCard
      title="离线时，你想被怎样称呼？"
      description="这个名字只会留在本地，不会飘到任何服务器上。"
      icon="person-20-regular"
      class="full-card"
    >
      <FluentTextBox
        v-model="settings.offlineUsername"
        placeholder="给自己取一个名字"
        max-length="32"
      />
    </FluentSettingsCard>

    </template>

    <template v-if="section === 'others'">
    <div id="settings-other" class="section-title">涟漪自己的小习惯</div>

    <div class="settings-grid">
      <FluentSettingsCard
        title="更新渠道"
        description="人家只会更新自己，不会碰你的世界。"
        icon="arrow-sync-20-regular"
      >
        <FluentComboBox v-model="updateChannel" :items="channelOptions" />
      </FluentSettingsCard>

      <FluentSettingsCard
        title="启动时看看有没有新版本"
        description="只是轻轻问一声；要不要更新，还是你说了算。"
        icon="arrow-clockwise-20-regular"
      >
        <FluentToggleSwitch
          v-model="settings.checkUpdatesOnStart"
          label="让人家替你留意"
        />
      </FluentSettingsCard>
    </div>

    <div class="settings-grid">
      <FluentSettingsCard
        title="关闭时留在托盘"
        description="想让人家在背景里等你，还是干脆道别？"
        icon="window-20-regular"
      >
        <FluentToggleSwitch
          v-model="settings.closeToTray"
          label="把涟漪收在托盘里"
        />
      </FluentSettingsCard>

      <FluentSettingsCard
        title="显示进阶选项"
        description="有些小路藏在更深的地方……想看看吗？"
        icon="options-20-regular"
      >
        <FluentToggleSwitch
          v-model="settings.showAdvanced"
          label="让人家把暗门打开"
        />
      </FluentSettingsCard>
    </div>

    <FluentSettingsCard
      title="Mod 文件名"
      description="下载后的文件会按这个格式命名；中文名来自 Modrinth 的中文简介缓存。"
      icon="document-20-regular"
      class="full-card"
    >
      <FluentComboBox v-model="modFileNameModel" :items="modFileNameOptions" />
    </FluentSettingsCard>

    <div class="settings-footnote">
      <FluentIcon icon="info-20-regular" :width="15" />
      伙伴做的每个选择都会被记在这台电脑上；人家不会把它们带走，也不会拿它们去换别的东西。
    </div>
    </template>
  </div>
</template>

<style scoped>
.settings-content {
  flex: 1;
  min-width: 0;
  min-height: 0;
  overflow-x: hidden;
  overflow-y: auto;
}

.settings-content :deep(.fluent-toggle-switch) {
  width: 100%;
  justify-content: space-between;
  gap: 16px;
}

.settings-content :deep(.toggle-switch-label) {
  flex: 1;
  min-width: 0;
}

.settings-alert {
  margin-bottom: 14px;
}

.section-title {
  margin-top: 22px;
}

.settings-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.full-card {
  margin-top: 12px;
}

.accent-row {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.accent-swatch {
  width: 28px;
  height: 28px;
  border-radius: 9px;
  border: 2px solid transparent;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: #fff;
  cursor: pointer;
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.22);
  transition: transform 0.15s ease, box-shadow 0.15s ease;
}

.accent-swatch:hover {
  transform: translateY(-1px);
}

.accent-swatch.selected {
  box-shadow:
    0 0 0 2px var(--bg-card-solid),
    0 0 0 4px var(--accent);
}

.accent-input {
  width: 126px;
  margin-left: auto;
}

.inline-control {
  display: flex;
  align-items: center;
  gap: 9px;
}

.folder-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-bottom: 10px;
}

.folder-row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 7px 9px;
  border: 1px solid var(--border-subtle);
  border-radius: 8px;
  background: var(--bg-code);
}

.folder-path {
  flex: 1;
  min-width: 0;
  font-size: 10.5px;
  color: var(--text-secondary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.folder-remove {
  border: 0;
  padding: 2px 4px;
  border-radius: 5px;
  background: transparent;
  color: var(--text-muted);
  font-size: 10.5px;
  cursor: pointer;
}

.folder-remove:hover {
  color: #c42b1c;
  background: rgba(196, 43, 28, 0.06);
}

.grow {
  flex: 1;
  min-width: 0;
}

.slider-row {
  display: flex;
  align-items: center;
  gap: 18px;
}

.media-sliders {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-top: 14px;
}

.media-slider {
  display: flex;
  align-items: center;
  gap: 12px;
}

.media-slider > span {
  width: 52px;
  flex-shrink: 0;
  font-size: 10.5px;
  color: var(--text-muted);
}

.media-slider strong {
  width: 48px;
  text-align: right;
  font-size: 10.5px;
  font-weight: 600;
  color: var(--accent);
}

.media-toggles {
  display: flex;
  align-items: center;
  gap: 18px;
  margin-top: 14px;
  flex-wrap: wrap;
}

.music-builtin-note {
  margin: 8px 0 0;
  color: var(--text-muted);
  font-size: 10px;
  line-height: 1.6;
}

.memory-value {
  flex: 0 0 64px;
  text-align: right;
  font-family: var(--font-num);
  font-size: 15px;
  font-weight: 600;
  color: var(--accent);
}

.settings-footnote {
  display: flex;
  align-items: flex-start;
  gap: 7px;
  margin-top: 22px;
  color: var(--text-muted);
  font-size: 11px;
  line-height: 1.7;
}

@media (max-width: 900px) {
  .settings-grid {
    grid-template-columns: minmax(0, 1fr);
  }

  .inline-control {
    flex-direction: column;
    align-items: stretch;
  }

  .accent-input {
    width: 100%;
    margin-left: 0;
  }
}
</style>

