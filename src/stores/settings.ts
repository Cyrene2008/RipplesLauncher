import { defineStore } from 'pinia'
import { reactive, ref, toRefs, watch } from 'vue'
import { bridge, isTauri } from '@/lib/bridge'

export type ThemeMode = 'system' | 'light' | 'dark'
export type MaterialMode = 'mica' | 'acrylic' | 'solid'
export type UpdateChannel = 'stable' | 'beta' | 'dev'
export type AccountMode = 'offline' | 'microsoft' | 'authlib'

// Public client id of the official RipplesLauncher Entra app. It is not a secret.
// Forks should replace this with their own app registration.
export const DEFAULT_MICROSOFT_CLIENT_ID = 'f37f822c-34e4-4564-87f8-510ecb0c5dd7'

export interface SettingsState {
  theme: ThemeMode
  accentColor: string
  material: MaterialMode
  language: 'zh-CN' | 'en-US'
  gameDirectory: string
  gameFolders: string[]
  javaPath: string
  memoryMb: number
  windowWidth: number
  windowHeight: number
  closeToTray: boolean
  updateChannel: UpdateChannel
  checkUpdatesOnStart: boolean
  showAdvanced: boolean
  offlineUsername: string
  accountMode: AccountMode
  microsoftClientId: string
  authlibServerUrl: string
  authlibAgentPath: string
  backgroundImage: string
  backgroundOpacity: number
  backgroundBlur: number
  musicPath: string
  musicVolume: number
  musicAutoplay: boolean
  musicLoop: boolean
  favoriteInstances: string[]
  hiddenInstances: string[]
  instanceAliases: Record<string, string>
  settingsVersion: number
}

const STORAGE_KEY = 'ripples.settings.v2'

function freshDefaults(): SettingsState {
  return {
    theme: 'light',
    accentColor: '#e85d9e',
    material: 'mica',
    language: 'zh-CN',
    gameDirectory: '',
    gameFolders: [],
    javaPath: '',
    memoryMb: 4096,
    windowWidth: 1280,
    windowHeight: 800,
    closeToTray: false,
    updateChannel: 'stable',
    checkUpdatesOnStart: true,
    showAdvanced: false,
    offlineUsername: 'Ripple',
    accountMode: 'offline',
    microsoftClientId: DEFAULT_MICROSOFT_CLIENT_ID,
    authlibServerUrl: '',
    authlibAgentPath: '',
    backgroundImage: '',
    backgroundOpacity: 70,
    backgroundBlur: 0,
    musicPath: '',
    musicVolume: 50,
    musicAutoplay: false,
    musicLoop: true,
    favoriteInstances: [],
    hiddenInstances: [],
    instanceAliases: {},
    settingsVersion: 1,
  }
}

export const defaultSettings: SettingsState = freshDefaults()

function normalize(value: Partial<SettingsState>): SettingsState {
  return {
    ...freshDefaults(),
    ...value,
    favoriteInstances: Array.isArray(value.favoriteInstances)
      ? value.favoriteInstances.filter((item): item is string => typeof item === 'string')
      : [],
    hiddenInstances: Array.isArray(value.hiddenInstances)
      ? value.hiddenInstances.filter((item): item is string => typeof item === 'string')
      : [],
    gameFolders: Array.isArray(value.gameFolders)
      ? value.gameFolders.filter((item): item is string => typeof item === 'string')
      : [],
    instanceAliases:
      value.instanceAliases && typeof value.instanceAliases === 'object'
        ? Object.fromEntries(
            Object.entries(value.instanceAliases).filter(
              (entry): entry is [string, string] => typeof entry[1] === 'string',
            ),
          )
        : {},
    accountMode:
      value.accountMode === 'microsoft' || value.accountMode === 'authlib'
        ? value.accountMode
        : 'offline',
    microsoftClientId:
      typeof value.microsoftClientId === 'string' && value.microsoftClientId.trim()
        ? value.microsoftClientId.trim()
        : DEFAULT_MICROSOFT_CLIENT_ID,
    authlibServerUrl:
      typeof value.authlibServerUrl === 'string' ? value.authlibServerUrl : '',
    authlibAgentPath:
      typeof value.authlibAgentPath === 'string' ? value.authlibAgentPath : '',
  }
}

function loadLocalSettings(): SettingsState {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (!raw) return freshDefaults()
    return normalize(JSON.parse(raw) as Partial<SettingsState>)
  } catch {
    return freshDefaults()
  }
}

export const useSettingsStore = defineStore('settings', () => {
  const state = reactive<SettingsState>(loadLocalSettings())
  const ready = ref(false)
  let saveTimer: number | undefined

  function persist(): void {
    if (saveTimer) window.clearTimeout(saveTimer)
    saveTimer = window.setTimeout(() => {
      try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(state))
      } catch {
        // Storage can be unavailable in hardened webviews; keep in-memory settings.
      }
      if (isTauri()) {
        void bridge.saveSettings({ ...state }).catch(() => {
          // A failed save should not interrupt the user's flow; the next change retries.
        })
      }
    }, 260)
  }

  watch(
    state,
    () => {
      if (ready.value) persist()
    },
    { deep: true },
  )

  async function hydrate(): Promise<void> {
    if (ready.value) return
    try {
      const loaded = await bridge.loadSettings()
      if (loaded) {
        Object.assign(state, normalize(loaded))
      }
    } catch {
      // Browser preview or unreadable config: keep the localStorage copy.
    }
    ready.value = true
  }

  function reset(): void {
    Object.assign(state, freshDefaults())
    persist()
  }

  return {
    ...toRefs(state),
    ready,
    hydrate,
    reset,
  }
})
