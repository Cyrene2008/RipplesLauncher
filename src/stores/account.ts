import { defineStore } from 'pinia'
import { ref } from 'vue'
import { bridge, isTauri } from '@/lib/bridge'
import type { AccountState, DeviceCode } from '@/types'

const emptyState = (): AccountState => ({
  connected: false,
  account: null,
  expiresIn: 0,
})

export const useAccountStore = defineStore('account', () => {
  const state = ref<AccountState>(emptyState())
  const device = ref<DeviceCode | null>(null)
  const polling = ref(false)
  const busy = ref(false)
  const error = ref('')
  const message = ref('')

  let timer: number | undefined
  let pollInterval = 5

  function stopPolling(): void {
    if (timer) {
      window.clearInterval(timer)
      timer = undefined
    }
    polling.value = false
  }

  async function refresh(): Promise<void> {
    if (!isTauri()) return
    try {
      state.value = await bridge.getAccountState()
    } catch {
      state.value = emptyState()
    }
  }

  async function pollOnce(): Promise<void> {
    const current = device.value
    if (!current || busy.value) return
    busy.value = true
    try {
      const result = await bridge.pollMicrosoftLogin(current.sessionId)
      message.value = result.message
      if (result.status === 'success') {
        stopPolling()
        device.value = null
        await refresh()
        return
      }
      if (result.status === 'slow_down') {
        pollInterval += 5
        restartTimer()
      }
    } catch (caught) {
      error.value = caught instanceof Error ? caught.message : String(caught)
      stopPolling()
      device.value = null
    } finally {
      busy.value = false
    }
  }

  function restartTimer(): void {
    if (timer) window.clearInterval(timer)
    timer = window.setInterval(() => {
      void pollOnce()
    }, Math.max(5, pollInterval) * 1000)
  }

  async function begin(clientId: string): Promise<void> {
    error.value = ''
    message.value = ''
    device.value = null
    stopPolling()
    try {
      const result = await bridge.beginMicrosoftLogin(clientId.trim())
      device.value = result
      pollInterval = Math.max(5, result.interval)
      polling.value = true
      restartTimer()
    } catch (caught) {
      error.value = caught instanceof Error ? caught.message : String(caught)
    }
  }

  function cancel(): void {
    stopPolling()
    device.value = null
    message.value = ''
    error.value = ''
  }

  async function logout(): Promise<void> {
    cancel()
    await bridge.logoutAccount()
    state.value = emptyState()
  }

  function dispose(): void {
    stopPolling()
  }

  return {
    state,
    device,
    polling,
    busy,
    error,
    message,
    refresh,
    begin,
    cancel,
    logout,
    dispose,
  }
})
