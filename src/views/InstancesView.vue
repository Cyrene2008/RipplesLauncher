<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import {
  FluentButton,
  FluentCard,
  FluentEmptyState,
  FluentIcon,
  FluentInfoBar,
  FluentTextBox,
} from 'vue-fluent-widgets'
import { bridge } from '@/lib/bridge'
import { useAppStore } from '@/stores/app'
import { useSettingsStore } from '@/stores/settings'
import type { InstanceSummary } from '@/types'

const app = useAppStore()
const settings = useSettingsStore()
const router = useRouter()

const search = ref('')

const filtered = computed(() => {
  const keyword = search.value.trim().toLowerCase()
  if (!keyword) return app.instances
  return app.instances.filter((item) =>
    [item.name, item.id, item.version, item.loader, item.gameDir]
      .join(' ')
      .toLowerCase()
      .includes(keyword),
  )
})

function relativeTime(seconds: number): string {
  if (!seconds) return '还没有留下痕迹'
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

function scan(): void {
  void app.refreshInstances()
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
            <h2>{{ instance.name }}</h2>
            <span class="rl-chip accent">{{ instance.loader }}</span>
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
          <div class="instance-path rl-mono">{{ instance.gameDir }}</div>
        </div>

        <div class="instance-meta">
          <span class="meta-time">{{ relativeTime(instance.lastModified) }}</span>
          <div class="instance-actions" @click.stop>
            <button class="icon-action" type="button" title="打开目录" @click="reveal(instance)">
              <FluentIcon icon="folder-20-regular" :width="17" />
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
        :title="app.loading ? '人家正在顺着目录找……' : '还没有找到世界呢'"
        :description="
          app.loading
            ? '给人家一点点时间，涟漪正在慢慢展开……'
            : '把一个已经安好的 .minecraft，或者装着世界的父目录填到上面，再点「就这里，找找看」，好吗？'
        "
      />
      <div class="empty-actions">
        <FluentButton variant="primary" @click="scan">再找一遍</FluentButton>
        <FluentButton variant="secondary" @click="router.push('/settings')">去习惯里看看</FluentButton>
      </div>
    </FluentCard>

    <div class="list-footnote">
      <FluentIcon icon="info-20-regular" :width="15" />
      涟漪不会替你带来游戏本体、模组、材质、光影、数据包或整合包……这里的每一页，都是从你自己的磁盘里轻轻翻出来的。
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
  gap: 4px;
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

.icon-action:hover {
  background: var(--bg-hover);
  border-color: var(--border-subtle);
  color: var(--accent);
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
</style>
