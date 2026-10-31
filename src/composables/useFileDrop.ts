import { onBeforeUnmount, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { bridge, isTauri } from '@/lib/bridge'
import { useAppStore } from '@/stores/app'
import { useTasksStore } from '@/stores/tasks'

export function useFileDrop() {
  const dragging = ref(false)
  const app = useAppStore()
  const router = useRouter()
  const tasks = useTasksStore()
  let unlisten: (() => void) | undefined

  async function handlePaths(paths: string[]): Promise<void> {
    if (!paths.length) return
    for (const path of paths) {
      const lower = path.toLowerCase()
      if (lower.endsWith('.jar') || lower.endsWith('.litemod')) {
        const instance = app.activeInstance
        if (!instance) {
          app.setNotice({
            severity: 'warning',
            title: '还没有选好世界呢',
            message: '先去「世界」页选一个世界，人家再把模组放进它的 mods。',
          })
          continue
        }
        const task = tasks.create(
          '把模组放进世界',
          `${instance.name} · ${path}`,
          ['检查文件', '放进 mods', '收尾'],
        )
        tasks.setStep(task.id, 0, 'done')
        tasks.setStep(task.id, 1, 'running')
        try {
          const target = await bridge.installMod(instance.gameDir, path)
          tasks.setStep(task.id, 1, 'done')
          tasks.setStep(task.id, 2, 'done')
          tasks.complete(task.id)
          app.setNotice({
            severity: 'success',
            title: '模组已经放好了',
            message: `${target} 已经住进 mods 了。`,
          })
          void app.refreshInstances()
        } catch (error) {
          const message = error instanceof Error ? error.message : String(error)
          tasks.fail(task.id, message)
          app.setNotice({
            severity: 'error',
            title: '没有放进 mods……',
            message,
          })
        }
      } else if (lower.endsWith('.zip') || lower.endsWith('.mrpack')) {
        await router.push({ name: 'instances', query: { import: path } })
        app.setNotice({
          severity: 'info',
          title: '整合包已经带到世界页',
          message: '确认一下路径，再点「导入」，好吗？',
        })
      } else {
        app.setNotice({
          severity: 'info',
          title: '这件东西人家还不认识',
          message: '现在可以拖入 .jar / .litemod（模组）或 .zip / .mrpack（整合包）。',
        })
      }
    }
  }

  onMounted(async () => {
    if (!isTauri()) return
    try {
      const { getCurrentWindow } = await import('@tauri-apps/api/window')
      unlisten = await getCurrentWindow().onDragDropEvent((event) => {
        const payload = event.payload
        if (payload.type === 'enter' || payload.type === 'over') {
          dragging.value = true
        } else if (payload.type === 'leave') {
          dragging.value = false
        } else if (payload.type === 'drop') {
          dragging.value = false
          void handlePaths(payload.paths)
        }
      })
    } catch {
      // Drag and drop is a convenience; the rest of the launcher still works without it.
    }
  })

  onBeforeUnmount(() => {
    unlisten?.()
  })

  return { dragging }
}
