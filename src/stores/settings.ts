import { defineStore } from 'pinia'
import { reactive, toRefs, watch } from 'vue'

export type ThemeMode = 'system' | 'light' | 'dark'
export type MaterialMode = 'mica' | 'acrylic' | 'solid'
export type UpdateChannel = 'stable' | 'beta' | 'dev'

export interface SettingsState {
  theme: ThemeMode
  accentColor: string
  material: MaterialMode
  language: 'zh-CN' | 'en-US'
  gameDirectory: string
  javaPath: string
  memoryMb: number
  windowWidth: number
  windowHeight: number
  closeToTray: boolean
  updateChannel: UpdateChannel
  checkUpdatesOnStart: boolean
  showAdvanced: boolean
  offlineUsername: string
}

const STORAGE_KEY = 'ripples.settings.v1'

export const defaultSettings: SettingsState = {
  theme: 'system',
  accentColor: '#4f8cff',
  material: 'mica',
  language: 'zh-CN',
  gameDirectory: '',
  javaPath: '',
  memoryMb: 4096,
  windowWidth: 1280,
  windowHeight: 800,
  closeToTray: false,
  updateChannel: 'stable',
  checkUpdatesOnStart: true,
  showAdvanced: false,
  offlineUsername: 'Ripple',
}

function loadSettings(): SettingsState {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (!raw) return { ...defaultSettings }
    return { ...defaultSettings, ...(JSON.parse(raw) as Partial<SettingsState>) }
  } catch {
    return { ...defaultSettings }
  }
}

export const useSettingsStore = defineStore('settings', () => {
  const state = reactive<SettingsState>(loadSettings())

  watch(
    state,
    (value) => {
      try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(value))
      } catch {
        // Storage can be unavailable in hardened webviews; keep in-memory settings.
      }
    },
    { deep: true },
  )

  function reset(): void {
    Object.assign(state, defaultSettings)
  }

  return {
    ...toRefs(state),
    reset,
  }
})
