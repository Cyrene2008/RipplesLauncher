<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { RouterView } from 'vue-router'
import { FluentTheme } from 'vue-fluent-widgets'
import { useAppStore } from '@/stores/app'
import { useSettingsStore } from '@/stores/settings'
import { useHotkeys } from '@/composables/useHotkeys'

const app = useAppStore()
const settings = useSettingsStore()
const theme = computed(() => settings.theme)
const accent = computed(() => settings.accentColor)

useHotkeys()

onMounted(async () => {
  await settings.hydrate()
  await app.initialize()
})
</script>

<template>
  <FluentTheme
    :theme="theme"
    :material="settings.material"
    :accent-color="accent"
    locale="zh-CN"
  >
    <RouterView />
  </FluentTheme>
</template>
