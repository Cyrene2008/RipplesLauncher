import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { listen } from '@tauri-apps/api/event'
import { bridge, isTauri } from '@/lib/bridge'
import type { AppInfo, InstanceSummary, JavaInfo, LaunchExit } from '@/types'
import { useSettingsStore } from './settings'

export const useAppStore = defineStore('app', () => {
  const settings = useSettingsStore()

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
      const result = await bridge.scanInstances(settings.gameDirectory || undefined)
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
    if (!settings.javaPath) {
      lastError.value = '还没有找到能开门的 Java 呀……去「习惯」页挑一个本机的 Java，好吗？'
      return
    }
    launchState.value = 'preparing'
    lastError.value = ''
    try {
      launchState.value = 'launching'
      const result = await bridge.launchInstance(instance.gameDir, instance.id, {
        javaPath: settings.javaPath,
        memoryMb: settings.memoryMb,
        username: settings.offlineUsername || 'Ripple',
        width: settings.windowWidth,
        height: settings.windowHeight,
        extraJvmArgs: '',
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

  return {
    appInfo,
    javaList,
    instances,
    activeInstanceId,
    activeInstance,
    activeJava,
    javaSummary,
    loading,
    javaLoading,
    lastError,
    initialized,
    launchState,
    lastLaunchPid,
    lastExit,
    initialize,
    refreshInstances,
    detectJava,
    setActiveInstance,
    launchActive,
    cancelLaunch,
  }
})
