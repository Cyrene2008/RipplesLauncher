import { defineStore } from 'pinia'
import { computed, reactive, ref, toRefs, watch } from 'vue'
import { bridge, isTauri } from '@/lib/bridge'

export type ThemeMode = 'system' | 'light' | 'dark'
export type MaterialMode = 'mica' | 'acrylic' | 'solid'
export type UpdateChannel = 'stable' | 'beta' | 'dev'
export type AccountMode = 'offline' | 'microsoft' | 'authlib'

export type ProfileKind = 'offline' | 'microsoft' | 'authlib'

export interface GameProfile {
  id: string
  kind: ProfileKind
  name: string
  uuid?: string
  skinUrl?: string
  authlibServerUrl?: string
  authlibAgentPath?: string
}

export interface SettingsState {
  theme: ThemeMode
  accentColor: string
  material: MaterialMode
  language: 'zh-CN' | 'en-US'
  gameDirectory: string
  gameFolders: string[]
  javaPath: string
  memoryMb: number
  memoryAuto: boolean
  downloadThreads: number
  lastModDirectory: string
  modFileNameStyle: 'keep' | 'name-version' | 'brackets' | 'plain'
  windowWidth: number
  windowHeight: number
  closeToTray: boolean
  updateChannel: UpdateChannel
  checkUpdatesOnStart: boolean
  showAdvanced: boolean
  offlineUsername: string
  accountMode: AccountMode
  authlibServerUrl: string
  authlibAgentPath: string
  profiles: GameProfile[]
  activeProfileId: string
  backgroundImage: string
  backgroundOpacity: number
  backgroundBlur: number
  musicPath: string
  musicVolume: number
  musicEnabled: boolean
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
    memoryAuto: true,
    downloadThreads: 8,
    lastModDirectory: '',
    modFileNameStyle: 'name-version',
    windowWidth: 1280,
    windowHeight: 800,
    closeToTray: false,
    updateChannel: 'stable',
    checkUpdatesOnStart: true,
    showAdvanced: false,
    offlineUsername: 'Ripple',
    accountMode: 'offline',
    authlibServerUrl: '',
    authlibAgentPath: '',
    profiles: [
      { id: 'offline-default', kind: 'offline', name: 'Ripple' },
    ],
    activeProfileId: 'offline-default',
    backgroundImage: '',
    backgroundOpacity: 70,
    backgroundBlur: 0,
    musicPath: '',
    musicVolume: 10,
    musicEnabled: true,
    musicAutoplay: true,
    musicLoop: true,
    favoriteInstances: [],
    hiddenInstances: [],
    instanceAliases: {},
    settingsVersion: 1,
  }
}

export const defaultSettings: SettingsState = freshDefaults()

function migratedProfiles(value: Partial<SettingsState>): GameProfile[] {
  const offlineName =
    typeof value.offlineUsername === 'string' && value.offlineUsername.trim()
      ? value.offlineUsername.trim()
      : 'Ripple'
  if (value.accountMode === 'microsoft') {
    return [{ id: 'microsoft-pending', kind: 'microsoft', name: '微软账号' }]
  }
  if (value.accountMode === 'authlib') {
    return [
      {
        id: 'authlib-default',
        kind: 'authlib',
        name: '第三方档案',
        authlibServerUrl:
          typeof value.authlibServerUrl === 'string' ? value.authlibServerUrl : '',
        authlibAgentPath:
          typeof value.authlibAgentPath === 'string' ? value.authlibAgentPath : '',
      },
    ]
  }
  return [{ id: 'offline-default', kind: 'offline', name: offlineName }]
}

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
    authlibServerUrl:
      typeof value.authlibServerUrl === 'string' ? value.authlibServerUrl : '',
    authlibAgentPath:
      typeof value.authlibAgentPath === 'string' ? value.authlibAgentPath : '',
    profiles:
      Array.isArray(value.profiles) && value.profiles.length
        ? value.profiles
            .filter(
              (item): item is GameProfile =>
                Boolean(item) &&
                typeof item.id === 'string' &&
                typeof item.name === 'string' &&
                ['offline', 'microsoft', 'authlib'].includes(String(item.kind)),
            )
            .map((item) => ({
              ...item,
              kind: item.kind as ProfileKind,
            }))
        : migratedProfiles(value),
    activeProfileId:
      typeof value.activeProfileId === 'string' ? value.activeProfileId : '',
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
        const initialProfileId = state.activeProfileId || state.profiles[0]?.id || ''
        if (initialProfileId) {
          setActiveProfile(initialProfileId)
        }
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

  const activeProfile = computed<GameProfile | null>(
    () =>
      state.profiles.find((profile) => profile.id === state.activeProfileId) ??
      state.profiles[0] ??
      null,
  )

  function setActiveProfile(id: string): void {
    const profile = state.profiles.find((item) => item.id === id)
    if (!profile) return
    state.activeProfileId = profile.id
    state.accountMode = profile.kind
    if (profile.kind === 'offline') {
      state.offlineUsername = profile.name
    }
    if (profile.kind === 'authlib') {
      state.authlibServerUrl = profile.authlibServerUrl || state.authlibServerUrl
      state.authlibAgentPath = profile.authlibAgentPath || state.authlibAgentPath
    }
  }

  function upsertProfile(profile: GameProfile): void {
    const existing = state.profiles.find(
      (item) =>
        item.id === profile.id ||
        (profile.kind === 'microsoft' &&
          item.kind === 'microsoft' &&
          item.uuid &&
          item.uuid === profile.uuid) ||
        (item.kind === profile.kind && item.name === profile.name),
    )
    if (existing) {
      Object.assign(existing, profile, { id: existing.id })
      state.activeProfileId = existing.id
    } else {
      state.profiles.push(profile)
      state.activeProfileId = profile.id
    }
    state.accountMode = profile.kind
  }

  function removeProfile(id: string): void {
    if (state.profiles.length <= 1) return
    state.profiles = state.profiles.filter((profile) => profile.id !== id)
    if (state.activeProfileId === id) {
      setActiveProfile(state.profiles[0]?.id ?? '')
    }
  }

  return {
    ...toRefs(state),
    ready,
    activeProfile,
    hydrate,
    reset,
    setActiveProfile,
    upsertProfile,
    removeProfile,
  }
})
