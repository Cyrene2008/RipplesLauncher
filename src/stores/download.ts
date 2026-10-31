import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { listen } from '@tauri-apps/api/event'
import { bridge, isTauri } from '@/lib/bridge'
import { useAppStore } from './app'
import type { DownloadDone, DownloadError, DownloadProgress } from '@/types'

export interface DownloadTaskState {
  taskId: string
  versionId: string
  label: string
  doneBytes: number
  totalBytes: number
  doneFiles: number
  totalFiles: number
  status: string
  message: string
}

export const useDownloadStore = defineStore('download', () => {
  const app = useAppStore()
  const tasks = ref<Record<string, DownloadTaskState>>({})
  const initialized = ref(false)
  const starting = ref(false)

  const activeTasks = computed(() =>
    Object.values(tasks.value).filter(
      (task) => !['done', 'error', 'canceled'].includes(task.status),
    ),
  )

  function ensureTask(taskId: string, versionId: string): DownloadTaskState {
    if (!tasks.value[taskId]) {
      tasks.value[taskId] = {
        taskId,
        versionId,
        label: '准备出发',
        doneBytes: 0,
        totalBytes: 0,
        doneFiles: 0,
        totalFiles: 0,
        status: 'preparing',
        message: '',
      }
    }
    return tasks.value[taskId]
  }

  async function initialize(): Promise<void> {
    if (initialized.value || !isTauri()) return
    initialized.value = true
    await listen<DownloadProgress>('download-progress', (event) => {
      const payload = event.payload
      const task = ensureTask(payload.taskId, payload.versionId)
      task.label = payload.label
      task.doneBytes = payload.doneBytes
      task.totalBytes = payload.totalBytes
      task.doneFiles = payload.doneFiles
      task.totalFiles = payload.totalFiles
      task.status = payload.status
    })
    await listen<DownloadDone>('download-done', (event) => {
      const payload = event.payload
      const task = ensureTask(payload.taskId, payload.versionId)
      task.status = payload.status
      task.message = payload.status === 'done' ? '已经准备好了' : '已经停下'
      if (payload.status === 'done') {
        app.setNotice({
          severity: 'success',
          title: '已经准备好了',
          message: `${payload.versionId} 已经从官方源安全地放好，可以去对应的页面看看。`,
        })
        void app.refreshInstances()
      }
    })
    await listen<DownloadError>('download-error', (event) => {
      const payload = event.payload
      const task = ensureTask(payload.taskId, payload.versionId)
      task.status = 'error'
      task.message = payload.message
      app.setNotice({
        severity: 'error',
        title: '下载没有完成',
        message: payload.message,
      })
    })
  }

  async function start(gameDir: string, versionId: string, threads = 8): Promise<string> {
    starting.value = true
    try {
      const result = await bridge.startVanillaInstall(gameDir, versionId, threads)
      ensureTask(result.taskId, result.versionId)
      return result.taskId
    } finally {
      starting.value = false
    }
  }

  async function startLoader(
    gameDir: string,
    gameVersion: string,
    kind: string,
    javaPath = '',
    threads = 8,
    loaderVersion = '',
  ): Promise<string> {
    starting.value = true
    try {
      const result = await bridge.startLoaderInstall(
        gameDir,
        gameVersion,
        kind,
        javaPath,
        threads,
        loaderVersion,
      )
      ensureTask(result.taskId, result.versionId)
      return result.taskId
    } finally {
      starting.value = false
    }
  }

  async function startOptifine(params: {
    gameDir: string
    gameVersion: string
    installerPath: string
    javaPath?: string
  }): Promise<string> {
    starting.value = true
    try {
      const result = await bridge.startOptifineInstall(params)
      ensureTask(result.taskId, result.versionId)
      return result.taskId
    } finally {
      starting.value = false
    }
  }

  async function startCurseForge(params: {
    projectId: string
    fileId: string
    gameDir: string
    kind: string
    targetName?: string
  }): Promise<string> {
    starting.value = true
    try {
      const result = await bridge.startCurseForgeInstall(params)
      ensureTask(result.taskId, result.versionId)
      return result.taskId
    } finally {
      starting.value = false
    }
  }

  async function startModrinth(params: {    projectId: string
    gameDir: string
    kind: string
    gameVersion: string
    loader: string
    versionId?: string
    targetName?: string
    threads?: number
  }): Promise<string> {
    starting.value = true
    try {
      const result = await bridge.startModrinthInstall(params)
      ensureTask(result.taskId, result.versionId)
      return result.taskId
    } finally {
      starting.value = false
    }
  }

  async function cancel(taskId: string): Promise<void> {
    await bridge.cancelDownload(taskId)
    const task = tasks.value[taskId]
    if (task) task.message = '正在轻轻停下……'
  }

  function clearFinished(): void {
    const next: Record<string, DownloadTaskState> = {}
    for (const [key, task] of Object.entries(tasks.value)) {
      if (!['done', 'error', 'canceled'].includes(task.status)) next[key] = task
    }
    tasks.value = next
  }

  return {
    tasks,
    activeTasks,
    initialized,
    starting,
    initialize,
    start,
    startLoader,
    startOptifine,
    startCurseForge,
    startModrinth,
    cancel,
    clearFinished,
  }
})
