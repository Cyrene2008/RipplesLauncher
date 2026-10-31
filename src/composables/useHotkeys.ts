import { onBeforeUnmount, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAppStore } from '@/stores/app'

function isTypingTarget(target: EventTarget | null): boolean {
  const element = target as HTMLElement | null
  if (!element) return false
  const tag = element.tagName?.toLowerCase()
  return (
    tag === 'input' ||
    tag === 'textarea' ||
    tag === 'select' ||
    element.isContentEditable === true
  )
}

export function useHotkeys(): void {
  const app = useAppStore()
  const router = useRouter()
  const route = useRoute()

  function onKeydown(event: KeyboardEvent): void {
    if (event.defaultPrevented) return

    if (event.key === 'Escape') {
      if (app.launchState === 'running' || app.launchState === 'launching') {
        event.preventDefault()
        void app.cancelLaunch()
        return
      }
      if (!isTypingTarget(event.target) && route.name !== 'home') {
        event.preventDefault()
        void router.push('/')
      }
      return
    }

    if (isTypingTarget(event.target)) return

    if (event.key === 'Enter' && route.name === 'home') {
      event.preventDefault()
      void app.launchActive()
      return
    }

    if (event.key === 'F5') {
      event.preventDefault()
      if (route.name === 'instances') {
        void app.refreshInstances()
      } else if (route.name === 'logs') {
        window.dispatchEvent(new CustomEvent('ripples:refresh-log'))
      }
    }
  }

  onMounted(() => {
    window.addEventListener('keydown', onKeydown)
  })
  onBeforeUnmount(() => {
    window.removeEventListener('keydown', onKeydown)
  })
}
