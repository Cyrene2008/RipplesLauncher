<script setup lang="ts">
import { computed } from 'vue'
import { RouterView, useRoute, useRouter } from 'vue-router'
import SideDock from '@/components/SideDock.vue'

const route = useRoute()
const router = useRouter()

const items = [
  { id: 'launch', label: '启动', icon: 'play-20-regular' },
  { id: 'personalize', label: '个性化', icon: 'color-20-regular' },
  { id: 'others', label: '其他', icon: 'apps-20-regular' },
]

const active = computed(() => {
  const name = String(route.name || '')
  if (name.includes('personalize')) return 'personalize'
  if (name.includes('others')) return 'others'
  return 'launch'
})

function go(id: string): void {
  void router.push(`/settings/${id}`)
}
</script>

<template>
  <div class="settings-shell">
    <SideDock :model-value="active" title="设置" :items="items" @update:model-value="go" />
    <RouterView v-slot="{ Component }">
      <Transition name="dock-swap" mode="out-in">
        <component :is="Component" :key="route.name" />
      </Transition>
    </RouterView>
  </div>
</template>

<style scoped>
.settings-shell {
  display: flex;
  height: 100%;
  min-height: 0;
  overflow: hidden;
}
</style>
