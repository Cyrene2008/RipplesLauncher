<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  FluentButton,
  FluentCard,
  FluentIcon,
  FluentInfoBar,
  FluentSelect,
  FluentTextBox,
} from 'vue-fluent-widgets'
import SideDock from '@/components/SideDock.vue'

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
        <span class="rl-chip accent">正在接入</span>
      </header>

      <FluentInfoBar
        severity="info"
        title="下载器正在接进来"
        message="官方版本、Modrinth 与 CurseForge 的列表会在这里出现；先让人家把页面和分类摆好。"
        :closable="false"
      />

      <template v-if="isVanilla">
        <FluentCard class="download-panel latest-panel">
          <div class="panel-head compact">
            <div>
              <div class="panel-kicker">最新版本</div>
              <h2>先挑一个想去的版本</h2>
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
          <p class="download-hint">官方版本列表接好后，这里会直接显示正式版、预览版和远古版。</p>
        </FluentCard>

        <div class="version-groups">
          <FluentCard v-for="group in ['正式版', '预览版', '远古版', '愚人节版']" :key="group" class="version-group">
            <div class="version-group-head">
              <span>{{ group }}</span>
              <FluentIcon icon="chevron-down-20-regular" :width="15" />
            </div>
            <p>正在等官方列表……</p>
          </FluentCard>
        </div>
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
