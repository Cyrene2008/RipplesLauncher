import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { listen } from '@tauri-apps/api/event'
import { bridge, isTauri } from '@/lib/bridge'
import type {
  AppInfo,
  AppNotice,
  InstanceSettings,
  InstanceSummary,
  JavaInfo,
  LaunchExit,
  LaunchStage,
} from '@/types'
import { useAccountStore } from './account'
import { useSettingsStore } from './settings'

export const useAppStore = defineStore('app', () => {
  const settings = useSettingsStore()
  const account = useAccountStore()

  const appInfo = ref<AppInfo | null>(null)
  const javaList = ref<JavaInfo[]>([])
  const instances = ref<InstanceSummary[]>([])
  const activeInstanceId = ref('')
  const loading = ref(false)
  const javaLoading = ref(false)
  const lastError = ref('')
  const initialized = ref(false)
  const launchState = ref<'idle' | 'preparing' | 'launching' | 'running' | 'canceling' | 'error'>('idle')
  const lastLaunchPid = ref<number | null>(null)
  const lastExit = ref<LaunchExit | null>(null)
  const launchStage = ref('')
  const launchProgress = ref(0)
  const notice = ref<AppNotice | null>(null)
  let noticeTimer: number | undefined

  const activeInstance = computed<InstanceSummary | null>(
    () => instances.value.find((item) => item.id === activeInstanceId.value) ?? null,
  )

  const activeJava = computed<JavaInfo | null>(() => {
    if (settings.javaPath) {
      return javaList.value.find((item) => item.path === settings.javaPath) ?? null
    }
    return javaList.value[0] ?? null
  })

  const javaSummary = computed(() => {
    if (javaLoading.value) return '人家在找 Java 呢……'
    if (!javaList.value.length) return '还没有找到 Java 呀'
    const java = activeJava.value
    return java ? `Java ${java.major} 在等你` : `找到了 ${javaList.value.length} 个 Java`
  })

  const javaCompatible = computed(() => {
    const instance = activeInstance.value
    const java = activeJava.value
    if (!instance || !java) return true
    return java.major >= instance.javaVersion
  })

  const javaWarning = computed(() => {
    const instance = activeInstance.value
    const java = activeJava.value
    if (!instance || !java || javaCompatible.value) return ''
    return `这个世界需要 Java ${instance.javaVersion} 以上，当前 Java ${java.major}……去「习惯」里换一把更合适的钥匙，好吗？`
  })

  async function initialize(): Promise<void> {
    if (initialized.value) return
    loading.value = true
    lastError.value = ''
    try {
      const [info, java] = await Promise.all([
        bridge.getAppInfo(),
        bridge.detectJava(),
      ])
      appInfo.value = info
      javaList.value = java
      const configuredJava = java.find((item) => item.path === settings.javaPath)
      if (!configuredJava) {
        settings.javaPath = java[0]?.path ?? ''
      }
      await refreshInstances()
      if (isTauri()) {
        try {
          await listen<LaunchExit>('launch-exit', (event) => {
            const payload = event.payload
            lastExit.value = payload
            if (payload.canceled || payload.success) {
              launchState.value = 'idle'
              lastError.value = ''
            } else {
              launchState.value = 'error'
              lastError.value = `世界停下了……退出码 ${payload.code ?? '未知'}。去看看「心跳」里的最后几页，好吗？`
            }
          })
          await listen<LaunchStage>('launch-stage', (event) => {
            launchStage.value = event.payload.stage
            launchProgress.value = event.payload.progress
          })
        } catch {
          // If the event bridge is unavailable, launch still works; only exit tracking is lost.
        }
      }
      initialized.value = true
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    } finally {
      loading.value = false
    }
  }

  async function refreshInstances(): Promise<void> {
    loading.value = true
    lastError.value = ''
    try {
      const roots = [settings.gameDirectory, ...settings.gameFolders]
        .map((root) => root.trim())
        .filter(Boolean)
      const lists = await Promise.all(
        (roots.length ? roots : [undefined]).map((root) => bridge.scanInstances(root)),
      )
      const merged = new Map<string, InstanceSummary>()
      for (const list of lists) {
        for (const item of list) {
          const alias = settings.instanceAliases[item.id]
          merged.set(item.versionDir.toLowerCase(), {
            ...item,
            name: alias?.trim() || item.name,
          })
        }
      }
      const result = [...merged.values()].sort(
    (a, b) => (b.lastLaunched || b.lastModified) - (a.lastLaunched || a.lastModified),
  )
      instances.value = result
      if (!activeInstanceId.value || !result.some((item) => item.id === activeInstanceId.value)) {
        activeInstanceId.value = result[0]?.id ?? ''
      }
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    } finally {
      loading.value = false
    }
  }

  async function detectJava(): Promise<void> {
    javaLoading.value = true
    try {
      javaList.value = await bridge.detectJava()
      if (!settings.javaPath && javaList.value.length) {
        settings.javaPath = javaList.value[0].path
      }
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    } finally {
      javaLoading.value = false
    }
  }

  function setActiveInstance(id: string): void {
    if (instances.value.some((item) => item.id === id)) {
      activeInstanceId.value = id
    }
  }

  async function launchActive(): Promise<void> {
    const instance = activeInstance.value
    if (!instance) {
      lastError.value = '伙伴，还没有选好要去的世界呢……先去「世界」页找找看，好吗？'
      return
    }
    launchState.value = 'preparing'
    lastError.value = ''
    launchStage.value = ''
    launchProgress.value = 0
    try {
      let overrides: InstanceSettings | null = null
      try {
        overrides = await bridge.loadInstanceSettings(instance.gameDir, instance.id)
      } catch {
        // Browser preview or unreadable overrides: follow global settings.
      }
      const javaPath =
        overrides?.javaMode === 'custom' && overrides.javaPath
          ? overrides.javaPath
          : settings.javaPath
      if (!javaPath) {
        launchState.value = 'error'
        lastError.value = '还没有找到能开门的 Java 呀……去「习惯」页挑一个本机的 Java，好吗？'
        return
      }
      const java = javaList.value.find((item) => item.path === javaPath)
      if (java && java.major < instance.javaVersion) {
        launchState.value = 'error'
        lastError.value = `这个世界需要 Java ${instance.javaVersion} 以上，当前 Java ${java.major}……换一把更合适的钥匙，好吗？`
        return
      }

      const profile = settings.activeProfile
      const accountMode = profile?.kind ?? settings.accountMode
      const username = profile?.name || settings.offlineUsername || 'Ripple'
      const authlibAgentPath = profile?.authlibAgentPath || settings.authlibAgentPath
      const authlibServerUrl = profile?.authlibServerUrl || settings.authlibServerUrl

      if (accountMode === 'microsoft') {
        if (!account.state.connected) {
          await account.restore()
        }
        if (!account.state.connected) {
          launchState.value = 'error'
          lastError.value =
            account.error ||
            '微软会话需要重新登录……去「账号」页把门推开，人家再陪你出发，好吗？'
          return
        }
      }

      launchState.value = 'launching'
      const memoryMode: InstanceSettings['memoryMode'] =
        overrides?.memoryMode ?? (settings.memoryAuto ? 'auto' : 'global')
      let memoryMb =
        memoryMode === 'custom' && overrides?.memoryMb
          ? overrides.memoryMb
          : settings.memoryMb
      if (memoryMode === 'auto' || (memoryMode === 'global' && settings.memoryAuto)) {
        try {
          const status = await bridge.prepareMemory()
          if (status.recommendedMb > 0) {
            memoryMb = status.recommendedMb
            settings.memoryMb = memoryMb
            setNotice({
              severity: 'info',
              title: '内存已经整理好了',
              message: `现在可用约 ${Math.round(status.availableMb / 1024)} GB，人家给这次出发留了 ${Math.round(memoryMb / 1024)} GB。`,
            })
          }
        } catch {
          // Auto memory is best-effort; fall back to the saved manual value.
        }
      }
      const result = await bridge.launchInstance(instance.gameDir, instance.id, {
        javaPath,
        memoryMb,
        username,
        width: settings.windowWidth,
        height: settings.windowHeight,
        extraJvmArgs: overrides?.jvmArgs ?? '',
        extraGameArgs: overrides?.gameArgs ?? '',
        javaMajor: java?.major ?? 0,
        accountMode,
        authlibAgentPath,
        authlibServerUrl,
        gcMode: overrides?.gcMode ?? 'auto',
        memoryOptimize: overrides?.memoryOptimize ?? false,
        preLaunchCommand: overrides?.preLaunchCommand ?? '',
        serverLogin: overrides?.serverLogin ?? 'inherit',
        disableLwjglUnsafe: overrides?.disableLwjglUnsafe ?? false,
        useHighPerformanceGpu: overrides?.useHighPerformanceGpu ?? false,
      })
      lastLaunchPid.value = result.pid
      if (lastExit.value?.pid !== result.pid) {
        launchState.value = 'running'
      }
    } catch (error) {
      launchState.value = 'error'
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function cancelLaunch(): Promise<void> {
    if (!lastLaunchPid.value) return
    launchState.value = 'canceling'
    lastError.value = ''
    try {
      await bridge.cancelLaunch(lastLaunchPid.value)
    } catch (error) {
      launchState.value = 'error'
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  function setNotice(value: AppNotice): void {
    notice.value = value
  }

  function clearNotice(): void {
    notice.value = null
  }

  return {
    appInfo,
    javaList,
    instances,
    activeInstanceId,
    activeInstance,
    activeJava,
    javaSummary,
    javaCompatible,
    javaWarning,
    loading,
    javaLoading,
    lastError,
    initialized,
    launchState,
    lastLaunchPid,
    lastExit,
    launchStage,
    launchProgress,
    notice,
    setNotice,
    clearNotice,
    initialize,
    refreshInstances,
    detectJava,
    setActiveInstance,
    launchActive,
    cancelLaunch,
  }
})
