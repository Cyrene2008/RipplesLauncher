<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { FluentButton, FluentIcon, FluentTextBox } from 'vue-fluent-widgets'
import { bridge } from '@/lib/bridge'
import type { InstallProject, ResourceEntry } from '@/types'

const props = defineProps<{
  open: boolean
  mod: ResourceEntry | null
  gameVersion: string
  loader: string
}>()

const emit = defineEmits<{
  close: []
  select: [project: InstallProject]
}>()

const query = ref('')
const results = ref<InstallProject[]>([])
const loading = ref(false)
const error = ref('')
const hasSearched = ref(false)

const normalized = (value: string): string =>
  value.toLowerCase().replace(/[^a-z0-9\u4e00-\u9fff]/g, '')

const sortedResults = computed(() => {
  const needle = normalized(query.value)
  return [...results.value].sort((left, right) => {
    const score = (hit: InstallProject): number => {
      const slug = normalized(hit.slug)
      const title = normalized(hit.title)
      let value = 0
      if (slug && slug === needle) value += 100
      else if (title && title === needle) value += 80
      else if (slug.includes(needle) || title.includes(needle)) value += 40
      if (hit.source === 'curseforge') value += 2
      return value + Math.log10(hit.downloads + 1)
    }
    return score(right) - score(left)
  })
})

function formatCount(value: number): string {
  if (value >= 1_000_000) return `${(value / 1_000_000).toFixed(1)}M`
  if (value >= 1_000) return `${(value / 1_000).toFixed(1)}K`
  return String(value)
}

async function runSearch(): Promise<void> {
  const term = query.value.trim()
  if (!term) return
  loading.value = true
  hasSearched.value = true
  error.value = ''
  const errors: string[] = []

  const searchModrinth = bridge
    .searchModrinth({
      projectType: 'mod',
      query: term,
      gameVersion: props.gameVersion,
      loader: props.loader,
      category: '',
      limit: 12,
    })
    .then((result) =>
      result.hits.map((hit) => ({ ...hit, source: 'modrinth' as const })),
    )
    .catch((cause: unknown) => {
      errors.push(cause instanceof Error ? cause.message : String(cause))
      return [] as InstallProject[]
    })

  const searchCurseForge = bridge
    .searchCurseForge({
      projectType: 'mod',
      query: term,
      gameVersion: props.gameVersion,
      loader: props.loader,
      limit: 12,
    })
    .then((result) =>
      result.hits.map((hit) => ({ ...hit, source: 'curseforge' as const })),
    )
    .catch((cause: unknown) => {
      errors.push(cause instanceof Error ? cause.message : String(cause))
      return [] as InstallProject[]
    })

  const [modrinth, curseforge] = await Promise.all([searchModrinth, searchCurseForge])
  const seen = new Set<string>()
  results.value = [...modrinth, ...curseforge].filter((hit) => {
    const key = `${hit.source}:${hit.projectId}`
    if (seen.has(key)) return false
    seen.add(key)
    return true
  })
  if (!results.value.length) {
    error.value = errors[0] || '两边都没有找到匹配的项目……换个关键词再试一次，好吗？'
  }
  loading.value = false
}

function choose(project: InstallProject): void {
  emit('select', project)
  emit('close')
}

watch(
  () => [props.open, props.mod] as const,
  ([open, mod]) => {
    if (!open || !mod) return
    query.value = (mod.modId || mod.name || '').trim()
    results.value = []
    error.value = ''
    hasSearched.value = false
    void runSearch()
  },
  { immediate: true },
)
</script>

<template>
  <Teleport to="body">
    <Transition name="lookup-fade">
      <div v-if="open" class="lookup-overlay" @click.self="emit('close')">
        <div class="lookup-panel" role="dialog" aria-modal="true" aria-label="查找 Mod 项目">
          <div class="lookup-head">
            <div class="lookup-title">
              <span class="lookup-icon"><FluentIcon icon="search-20-regular" :width="18" /></span>
              <div>
                <strong>找到这个 Mod 的项目</strong>
                <span>{{ mod?.name }} · {{ mod?.modId || '没有 modId' }}</span>
              </div>
            </div>
            <button type="button" class="lookup-close" @click="emit('close')">
              <FluentIcon icon="dismiss-20-regular" :width="15" />
            </button>
          </div>

          <div class="lookup-search">
            <FluentTextBox
              v-model="query"
              placeholder="输入 Mod 名称、modId 或英文名"
              clearable
              @keyup.enter="runSearch"
            />
            <FluentButton variant="primary" :disabled="loading" @click="runSearch">
              <FluentIcon icon="search-20-regular" :width="14" />
              {{ loading ? '正在找……' : '搜索' }}
            </FluentButton>
          </div>

          <div class="lookup-hint">
            两边都会查：Modrinth 和 CurseForge。选中后就能看版本、安装或更新。
          </div>

          <div v-if="loading" class="lookup-state">
            <FluentIcon icon="arrow-clockwise-20-regular" :width="17" class="spin" />
            人家正在翻项目目录……
          </div>
          <div v-else-if="results.length" class="lookup-results">
            <button
              v-for="hit in sortedResults"
              :key="`${hit.source}-${hit.projectId}`"
              type="button"
              class="lookup-result"
              @click="choose(hit)"
            >
              <span class="lookup-logo">
                <img v-if="hit.iconUrl" :src="hit.iconUrl" alt="" loading="lazy" />
                <FluentIcon v-else icon="puzzle-piece-20-regular" :width="20" />
              </span>
              <span class="lookup-copy">
                <span class="lookup-name">
                  {{ hit.title }}
                  <span class="lookup-source">{{ hit.source === 'curseforge' ? 'CurseForge' : 'Modrinth' }}</span>
                </span>
                <span class="lookup-desc">{{ hit.description }}</span>
                <span class="lookup-meta">
                  {{ formatCount(hit.downloads) }} 次下载
                  <template v-if="hit.gameVersions.length">
                    · {{ hit.gameVersions.slice(0, 3).join(' / ') }}
                  </template>
                  <template v-if="hit.loaders.length">
                    · {{ hit.loaders.join(' / ') }}
                  </template>
                </span>
              </span>
              <FluentIcon icon="chevron-right-20-regular" :width="15" class="lookup-arrow" />
            </button>
          </div>
          <div v-else-if="hasSearched && error" class="lookup-state error">{{ error }}</div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.lookup-overlay {
  position: fixed;
  inset: 0;
  z-index: 120;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
  background: rgba(32, 18, 30, 0.28);
  backdrop-filter: blur(6px);
}

.lookup-panel {
  width: min(620px, 100%);
  max-height: min(680px, calc(100vh - 48px));
  display: flex;
  flex-direction: column;
  padding: 18px;
  border: 1px solid var(--border-strong);
  border-radius: 18px;
  background: var(--bg-card-solid);
  box-shadow: var(--shadow-8);
}

.lookup-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
}

.lookup-title {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
}

.lookup-icon {
  width: 36px;
  height: 36px;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 10px;
  background: var(--rl-accent-soft);
  color: var(--accent);
}

.lookup-title div {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.lookup-title strong {
  color: var(--text-primary);
  font-size: 14px;
}

.lookup-title span {
  color: var(--text-muted);
  font-size: 10.5px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.lookup-close {
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
}

.lookup-close:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.lookup-search {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 14px;
}

.lookup-search > :first-child {
  flex: 1;
  min-width: 0;
}

.lookup-hint {
  margin-top: 8px;
  color: var(--text-muted);
  font-size: 10px;
  line-height: 1.5;
}

.lookup-state {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  min-height: 120px;
  color: var(--text-muted);
  font-size: 11px;
}

.lookup-state.error {
  color: #c42b1c;
}

.lookup-results {
  margin-top: 10px;
  overflow-y: auto;
  min-height: 0;
}

.lookup-result {
  width: 100%;
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 9px 8px;
  border: 0;
  border-radius: 10px;
  background: transparent;
  text-align: left;
  cursor: pointer;
}

.lookup-result:hover {
  background: var(--bg-hover);
}

.lookup-logo {
  width: 38px;
  height: 38px;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border-radius: 9px;
  background: var(--bg-hover);
  color: var(--accent);
}

.lookup-logo img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.lookup-copy {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.lookup-name {
  color: var(--text-primary);
  font-size: 11.5px;
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.lookup-source {
  margin-left: 6px;
  padding: 1px 5px;
  border-radius: 999px;
  background: var(--rl-accent-soft);
  color: var(--accent);
  font-size: 8.5px;
  font-weight: 500;
}

.lookup-desc {
  color: var(--text-muted);
  font-size: 10px;
  line-height: 1.45;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.lookup-meta {
  color: var(--text-muted);
  font-size: 9px;
}

.lookup-arrow {
  flex-shrink: 0;
  margin-top: 12px;
  color: var(--text-muted);
}

.lookup-fade-enter-active,
.lookup-fade-leave-active {
  transition: opacity 0.16s ease;
}

.lookup-fade-enter-from,
.lookup-fade-leave-to {
  opacity: 0;
}

.spin {
  animation: lookup-spin 0.9s linear infinite;
}

@keyframes lookup-spin {
  to {
    transform: rotate(360deg);
  }
}
</style>
