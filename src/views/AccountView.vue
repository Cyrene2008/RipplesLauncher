<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import {
  FluentButton,
  FluentCard,
  FluentIcon,
  FluentInfoBar,
  FluentTextBox,
} from 'vue-fluent-widgets'
import SegmentedControl from '@/components/SegmentedControl.vue'
import { bridge, isTauri } from '@/lib/bridge'
import { useAccountStore } from '@/stores/account'
import { useSettingsStore } from '@/stores/settings'
import type { AccountMode } from '@/stores/settings'

const account = useAccountStore()
const settings = useSettingsStore()
const copied = ref('')
const pickError = ref('')
const newProfileName = ref('')
const reviewUrl = 'https://aka.ms/mce-reviewappid'

const profiles = computed(() => settings.profiles)
const offlineName = computed({
  get: () => {
    const active = settings.activeProfile
    return active?.kind === 'offline' ? active.name : settings.offlineUsername
  },
  set: (value: string) => {
    settings.offlineUsername = value
    const active = settings.activeProfile
    if (active?.kind === 'offline') {
      active.name = value
    }
  },
})
const kindLabel = (kind: string): string => {
  if (kind === 'microsoft') return '微软正版'
  if (kind === 'authlib') return '第三方认证'
  return '离线档案'
}

function profileInitial(name: string): string {
  return (name || 'R').slice(0, 1).toUpperCase()
}

function activateProfile(id: string): void {
  settings.setActiveProfile(id)
  const profile = settings.profiles.find((item) => item.id === id)
  if (profile?.kind === 'microsoft' && !account.state.connected) {
    void account.restore()
  }
}

function createOfflineProfile(): void {
  const name = newProfileName.value.trim()
  if (!name) return
  settings.upsertProfile({
    id: `offline-${crypto.randomUUID()}`,
    kind: 'offline',
    name,
  })
  newProfileName.value = ''
}

function saveAuthlibProfile(): void {
  if (!settings.authlibServerUrl.trim()) {
    pickError.value = '先把第三方认证服务器地址填上，人家才存得住这份档案。'
    return
  }
  const active = settings.activeProfile
  const name =
    newProfileName.value.trim() ||
    (active?.kind === 'authlib' ? active.name : '') ||
    '第三方档案'
  settings.upsertProfile({
    id:
      active?.kind === 'authlib'
        ? active.id
        : `authlib-${crypto.randomUUID()}`,
    kind: 'authlib',
    name,
    authlibServerUrl: settings.authlibServerUrl.trim(),
    authlibAgentPath: settings.authlibAgentPath.trim(),
  })
  newProfileName.value = ''
  pickError.value = ''
}

function removeProfile(id: string): void {
  settings.removeProfile(id)
}

watch(
  () => account.state.connected,
  (connected) => {
    const profile = account.state.account
    if (!connected || !profile) return
    settings.upsertProfile({
      id: `microsoft-${profile.uuid}`,
      kind: 'microsoft',
      name: profile.name,
      uuid: profile.uuid,
      skinUrl: profile.skinUrl,
    })
  },
)

const mode = computed({
  get: () => settings.accountMode,
  set: (value: string) => {
    settings.accountMode = value as AccountMode
    const existing = settings.profiles.find((item) => item.kind === value)
    if (existing) {
      settings.setActiveProfile(existing.id)
    }
  },
})

const modeOptions = [
  { label: '离线', value: 'offline' },
  { label: '微软正版', value: 'microsoft' },
  { label: '第三方', value: 'authlib' },
]

const profile = computed(() => account.state.account)
const connected = computed(() => account.state.connected)
const device = computed(() => account.device)
const canBegin = computed(() => !account.polling && !account.busy)

const expiresMinutes = computed(() =>
  device.value ? Math.max(1, Math.ceil(device.value.expiresIn / 60)) : 15,
)

const initial = computed(() => {
  const name = profile.value?.name || settings.offlineUsername || 'R'
  return name.slice(0, 1).toUpperCase()
})

const sessionLabel = computed(() => {
  if (settings.accountMode === 'offline') {
    const name = settings.activeProfile?.name || settings.offlineUsername || 'Ripple'
    return `离线档案 · ${name}`
  }
  if (settings.accountMode === 'authlib') {
    return settings.activeProfile?.kind === 'authlib'
      ? `第三方档案 · ${settings.activeProfile.name}`
      : '第三方档案 · 待保存'
  }
  if (account.restoring) return '正在接上之前的会话……'
  if (connected.value) {
    const minutes = Math.ceil(account.state.expiresIn / 60)
    const span = minutes >= 60 ? `${Math.ceil(minutes / 60)} 小时` : `${minutes} 分钟`
    return `本次会话有效 · 约 ${span}`
  }
  if (profile.value) return '档案还在，但这次会话需要重新登录'
  return '还没有登录'
})

const microsoftBlocked = computed(() => {
  const message = account.error.toLowerCase()
  return message.includes('放行') || message.includes('mojang')
})

const microsoftStatus = computed(() => {
  if (connected.value) return '已登录'
  if (account.restoring) return '恢复中'
  if (microsoftBlocked.value) return '等放行'
  if (profile.value) return '需要重新登录'
  return '未登录'
})

async function beginLogin(): Promise<void> {
  copied.value = ''
  await account.begin()
}

async function copyCode(): Promise<void> {
  if (!device.value) return
  try {
    await navigator.clipboard.writeText(device.value.userCode)
    copied.value = '用户码已经放进剪贴板了'
  } catch {
    copied.value = '剪贴板没有打开……伙伴手动抄一下吧'
  }
}

function openVerification(): void {
  if (device.value) void bridge.openUrl(device.value.verificationUri)
}

function openReviewPage(): void {
  void bridge.openUrl(reviewUrl)
}

async function pickAgent(): Promise<void> {
  pickError.value = ''
  if (!isTauri()) {
    pickError.value = '桌面端才会打开文件选择器；预览里可以直接填路径。'
    return
  }
  try {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [{ name: 'authlib-injector', extensions: ['jar'] }],
    })
    if (typeof selected === 'string') {
      settings.authlibAgentPath = selected
    }
  } catch (error) {
    pickError.value = error instanceof Error ? error.message : String(error)
  }
}

async function logout(): Promise<void> {
  await account.logout()
}

onMounted(() => {
  void account.refresh()
  if (
    settings.accountMode === 'microsoft' ||
    settings.activeProfile?.kind === 'microsoft'
  ) {
    if (!account.state.connected) {
      void account.restore()
    }
  }
})

watch(mode, (value) => {
  if (value === 'microsoft' && !account.state.connected) {
    void account.restore()
  }
})
</script>

<template>
  <div class="page account-page">
    <header class="account-header">
      <div>
        <div class="account-eyebrow">IDENTITY · 三条路</div>
        <h1>账号</h1>
        <p>正版、离线、第三方，三条路各自安静地走，不互相替代。</p>
      </div>
      <span class="rl-chip" :class="{ accent: connected }">{{ sessionLabel }}</span>
    </header>

    <FluentInfoBar
      v-if="account.error"
      severity="error"
      title="这一圈没有接稳……"
      :message="account.error"
      closable
      class="account-alert"
      @close="account.error = ''"
    />
    <FluentInfoBar
      v-else-if="account.message"
      severity="info"
      title="人家在等你的回音"
      :message="account.message"
      :closable="false"
      class="account-alert"
    />

    <FluentCard class="account-card profile-manager">
      <div class="profile-manager-head">
        <div>
          <div class="account-kicker">你的档案</div>
          <p>离线、正版、第三方都可以留在这里，出发前点一下就能换人。</p>
        </div>
        <span class="rl-chip">{{ profiles.length }} 份</span>
      </div>

      <div class="profile-list">
        <div
          v-for="profile in profiles"
          :key="profile.id"
          class="profile-entry"
          :class="{ active: profile.id === settings.activeProfileId }"
          role="button"
          tabindex="0"
          @click="activateProfile(profile.id)"
          @keyup.enter="activateProfile(profile.id)"
        >
          <span class="profile-avatar">
            <img v-if="profile.skinUrl" :src="profile.skinUrl" alt="" />
            <span v-else>{{ profileInitial(profile.name) }}</span>
          </span>
          <span class="profile-entry-copy">
            <strong>{{ profile.name }}</strong>
            <span>{{ kindLabel(profile.kind) }}</span>
          </span>
          <span v-if="profile.id === settings.activeProfileId" class="rl-chip accent">当前</span>
          <button
            type="button"
            class="profile-remove"
            title="移除这份档案"
            :disabled="profiles.length <= 1"
            @click.stop="removeProfile(profile.id)"
          >
            <FluentIcon icon="dismiss-20-regular" :width="14" />
          </button>
        </div>
      </div>

      <div class="profile-create">
        <FluentTextBox v-model="newProfileName" placeholder="新档案的名字" clearable />
        <FluentButton variant="secondary" @click="createOfflineProfile">新建离线</FluentButton>
        <FluentButton variant="subtle" @click="saveAuthlibProfile">保存第三方档案</FluentButton>
      </div>
    </FluentCard>

    <FluentCard class="account-mode-card">
      <div class="account-mode-copy">
        <div class="account-kicker">这次想走哪条路？</div>
        <p>选中的路会决定用哪个名字出发，不会替你把世界搬走。</p>
      </div>
      <SegmentedControl v-model="mode" :items="modeOptions" aria-label="账号模式" />
    </FluentCard>

    <div v-if="mode === 'offline'" class="account-grid">
      <FluentCard class="account-card">
        <div class="account-card-head">
          <span class="account-icon"><FluentIcon icon="wifi-off-20-regular" :width="20" /></span>
          <div>
            <h2>离线档案</h2>
            <p>只在本机启动，不需要联网。</p>
          </div>
          <span class="rl-chip">可用</span>
        </div>
        <FluentTextBox v-model="offlineName" placeholder="给自己起一个名字" />
        <p class="account-hint">这个名字只留在本机，不会飘到服务器上。</p>
      </FluentCard>

      <FluentCard class="account-card account-note-card">
        <h2>它不会做什么</h2>
        <ul>
          <li>不会假装成别人的正版账号。</li>
          <li>不会把离线名字写进别人的账号。</li>
          <li>不会替你绕过服务器的白名单。</li>
        </ul>
      </FluentCard>
    </div>

    <div v-else-if="mode === 'microsoft'" class="account-grid">
      <FluentCard class="account-card account-microsoft-card">
        <div class="account-card-head">
          <span class="account-icon microsoft"><FluentIcon icon="person-20-regular" :width="20" /></span>
          <div>
            <h2>Microsoft 正版</h2>
            <p>用微软账号登录，确认你拥有游戏，然后出发。</p>
          </div>
          <span class="rl-chip" :class="{ accent: connected, warn: !connected }">
            {{ microsoftStatus }}
          </span>
        </div>

        <template v-if="profile">
          <div class="profile-row">
            <div class="profile-avatar">
              <img v-if="profile.skinUrl" :src="profile.skinUrl" alt="" />
              <span v-else>{{ initial }}</span>
            </div>
            <div class="profile-copy">
              <strong>{{ profile.name }}</strong>
              <span>{{ profile.uuid }}</span>
            </div>
            <FluentButton variant="subtle" size="sm" @click="logout">退出</FluentButton>
          </div>
          <p class="account-hint">
            令牌已经交给系统凭据库；下次打开 RL 时会自动接上。人家只保存刷新令牌，不保存密码。
          </p>
        </template>

        <template v-else-if="device">
          <div class="device-code-row">
            <div>
              <span class="device-label">在微软页面输入</span>
              <strong class="device-code">{{ device.userCode }}</strong>
            </div>
            <FluentButton variant="secondary" size="sm" @click="copyCode">复制代码</FluentButton>
          </div>
          <div class="device-actions">
            <FluentButton variant="primary" @click="openVerification">
              <FluentIcon icon="open-20-regular" :width="15" />
              打开微软登录页
            </FluentButton>
            <FluentButton
              variant="secondary"
              :disabled="account.busy"
              @click="account.pollNow()"
            >
              <FluentIcon icon="arrow-clockwise-20-regular" :width="15" />
              再问一次
            </FluentButton>
            <span class="device-expiry">这枚码约 {{ expiresMinutes }} 分钟内有效</span>
          </div>
          <p class="device-status">
            <span class="status-dot" :class="{ live: account.polling }" />
            {{
              account.busy
                ? '人家正在问微软……'
                : account.message || '人家每隔几秒会轻轻问一次微软。'
            }}
          </p>
          <p v-if="copied" class="account-hint">{{ copied }}</p>
          <p class="account-hint">用拥有 Minecraft Java 版的那个微软账号登录，并同意授权。</p>
        </template>

        <template v-else>
          <p class="account-hint">
            官方登录由 RL 内置，不需要填任何 ID；点一下，去微软页面授权就好。
          </p>
          <div class="account-actions">
            <FluentButton variant="primary" :disabled="!canBegin" @click="beginLogin">
              <FluentIcon icon="person-20-regular" :width="15" />
              {{ account.polling ? '人家在等微软回音……' : '开始微软登录' }}
            </FluentButton>
            <FluentButton
              v-if="account.polling"
              variant="subtle"
              @click="account.cancel()"
            >
              先不登了
            </FluentButton>
          </div>
        </template>
      </FluentCard>

      <FluentCard v-if="microsoftBlocked" class="account-card account-blocked-card">
        <div class="account-card-head">
          <span class="account-icon"><FluentIcon icon="clock-20-regular" :width="20" /></span>
          <div>
            <h2>微软已经完成，轮到 Mojang</h2>
            <p>RL 的 AppID 还在等 Mojang 审核放行；放行前，最后一步会返回 403。</p>
          </div>
        </div>
        <p class="blocked-message">{{ account.error }}</p>
        <div class="blocked-actions">
          <FluentButton variant="secondary" size="sm" @click="openReviewPage">
            <FluentIcon icon="open-20-regular" :width="15" />
            打开 Mojang 审核页
          </FluentButton>
          <FluentButton variant="subtle" size="sm" @click="beginLogin">重新开始登录</FluentButton>
        </div>
      </FluentCard>

      <FluentCard class="account-card account-note-card">
        <h2>现在的真实状态</h2>
        <ul>
          <li>登录验证已经通过前面的步骤。</li>
          <li v-if="connected">官方登录已经放行；所有权校验通过。</li>
          <li v-else-if="microsoftBlocked">官方登录还在等 Mojang 放行。</li>
          <li v-else>登录后会确认你拥有游戏；状态会如实显示。</li>
          <li>官方模式会确认游戏所有权；没有所有权就不会放行。</li>
          <li>人家不会借用别家的登录身份。</li>
        </ul>
      </FluentCard>
    </div>

    <div v-else class="account-grid">
      <FluentCard class="account-card">
        <div class="account-card-head">
          <span class="account-icon"><FluentIcon icon="globe-20-regular" :width="20" /></span>
          <div>
            <h2>第三方认证</h2>
            <p>连接兼容的第三方认证服务器；档案会记住地址和 agent。</p>
          </div>
          <span class="rl-chip" :class="{ accent: settings.activeProfile?.kind === 'authlib' }">
            {{
              settings.activeProfile?.kind === 'authlib'
                ? settings.activeProfile.name
                : '未选中档案'
            }}
          </span>
        </div>
        <label class="field-label">认证服务器地址</label>
        <FluentTextBox
          v-model="settings.authlibServerUrl"
          placeholder="https://example.com/api/yggdrasil"
          clearable
        />
        <label class="field-label">authlib-injector.jar</label>
        <div class="inline-control">
          <FluentTextBox
            v-model="settings.authlibAgentPath"
            placeholder="本机 jar 路径"
            clearable
            class="grow"
          />
          <FluentButton variant="secondary" size="sm" @click="pickAgent">选择文件</FluentButton>
        </div>
        <p class="account-hint">
          需要伙伴自己提供认证文件；启动器不内置、不分发，也不会改写服务器。
        </p>
        <div class="account-actions">
          <FluentButton variant="secondary" @click="saveAuthlibProfile">
            <FluentIcon icon="save-20-regular" :width="15" />
            保存为当前第三方档案
          </FluentButton>
        </div>
        <FluentInfoBar
          v-if="pickError"
          severity="warning"
          title="文件没有选好"
          :message="pickError"
          :closable="false"
        />
      </FluentCard>

      <FluentCard class="account-card account-note-card">
        <h2>它不会做什么</h2>
        <ul>
          <li>不会把 agent jar 打包进启动器。</li>
          <li>不会碰别人的账号，也不会借用别人的身份。</li>
          <li>不会改写服务器地址或绕过服务器自己的验证。</li>
        </ul>
      </FluentCard>
    </div>
  </div>
</template>

<style scoped>
.account-page {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.account-page > * {
  flex-shrink: 0;
}

.account-header {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 18px;
}

.account-header h1 {
  margin: 6px 0 4px;
  font-size: 30px;
  font-weight: 700;
  color: var(--text-primary);
}

.account-header p {
  color: var(--text-muted);
  font-size: 12.5px;
}

.account-eyebrow {
  color: var(--accent);
  font-size: 10px;
  font-weight: 650;
  letter-spacing: 0.16em;
}

.account-kicker {
  margin-bottom: 4px;
  color: var(--text-secondary);
  font-size: 11px;
  font-weight: 650;
}

.account-alert {
  margin: 0;
}

.profile-manager {
  padding: 18px 20px;
}

.profile-manager-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
}

.profile-manager-head p {
  margin: 3px 0 0;
  color: var(--text-muted);
  font-size: 11px;
}

.profile-list {
  display: flex;
  flex-wrap: wrap;
  gap: 7px;
  margin-top: 14px;
}

.profile-entry {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 190px;
  padding: 7px 9px;
  border: 1px solid var(--border-subtle);
  border-radius: 10px;
  background: color-mix(in srgb, var(--bg-card-solid) 62%, transparent);
  cursor: pointer;
}

.profile-entry:hover {
  border-color: var(--border-strong);
}

.profile-entry.active {
  border-color: color-mix(in srgb, var(--accent) 34%, var(--border-subtle));
  background: var(--rl-accent-soft);
}

.profile-entry .profile-avatar {
  width: 30px;
  height: 30px;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border-radius: 8px;
  background: linear-gradient(145deg, var(--accent), color-mix(in srgb, var(--accent) 42%, #ffd4e8));
  color: #fff;
  font-size: 11px;
  font-weight: 700;
}

.profile-avatar img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  image-rendering: pixelated;
}

.profile-entry-copy {
  min-width: 0;
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.profile-entry-copy strong {
  color: var(--text-primary);
  font-size: 11.5px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.profile-entry-copy span {
  color: var(--text-muted);
  font-size: 9px;
}

.profile-remove {
  width: 22px;
  height: 22px;
  flex-shrink: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
}

.profile-remove:hover:not(:disabled) {
  background: rgba(196, 43, 28, 0.08);
  color: #c42b1c;
}

.profile-remove:disabled {
  opacity: 0.3;
  cursor: default;
}

.profile-create {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 12px;
  padding-top: 12px;
  border-top: 1px solid var(--border-subtle);
}

.profile-create > :first-child {
  flex: 1;
  min-width: 0;
}

.account-mode-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 20px;
  padding: 18px 20px;
}

.account-mode-copy p {
  margin-top: 5px;
  color: var(--text-muted);
  font-size: 11.5px;
}

.account-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.45fr) minmax(0, 1fr);
  gap: 18px;
  align-items: start;
}

.account-card {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 22px;
}

.account-card-head {
  display: flex;
  align-items: flex-start;
  gap: 12px;
}

.account-card-head h2 {
  margin: 0 0 3px;
  font-size: 16px;
  color: var(--text-primary);
}

.account-card-head p {
  color: var(--text-muted);
  font-size: 11.5px;
  line-height: 1.6;
}

.account-card-head .rl-chip {
  margin-left: auto;
  flex-shrink: 0;
}

.account-icon {
  width: 38px;
  height: 38px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 12px;
  color: var(--accent);
  background: var(--rl-accent-soft);
  flex-shrink: 0;
}

.account-icon.microsoft {
  color: #4f8cff;
  background: rgba(79, 140, 255, 0.1);
}

.account-note-card h2 {
  font-size: 14px;
  color: var(--text-primary);
}

.account-note-card ul {
  display: flex;
  flex-direction: column;
  gap: 9px;
  margin: 0;
  padding-left: 18px;
  color: var(--text-muted);
  font-size: 12px;
  line-height: 1.7;
}

.account-hint {
  color: var(--text-muted);
  font-size: 11px;
  line-height: 1.7;
}

.field-label {
  margin-top: 2px;
  color: var(--text-secondary);
  font-size: 11px;
  font-weight: 600;
}

.account-actions,
.device-actions {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

.inline-control {
  display: flex;
  align-items: center;
  gap: 8px;
}

.grow {
  flex: 1;
  min-width: 0;
}

.profile-row {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 12px;
  border: 1px solid var(--border-subtle);
  border-radius: 14px;
  background: color-mix(in srgb, var(--bg-card-solid) 72%, transparent);
}

.profile-avatar {
  width: 46px;
  height: 46px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 12px;
  overflow: hidden;
  background: var(--rl-accent-soft);
  color: var(--accent);
  font-size: 18px;
  font-weight: 700;
}

.profile-avatar img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  image-rendering: pixelated;
}

.profile-copy {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.profile-copy strong {
  color: var(--text-primary);
  font-size: 14px;
}

.profile-copy span {
  color: var(--text-muted);
  font-size: 10.5px;
  overflow: hidden;
  text-overflow: ellipsis;
}

.profile-row .fluent-button {
  margin-left: auto;
}

.device-code-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  padding: 16px 18px;
  border: 1px dashed color-mix(in srgb, var(--accent) 36%, var(--border-subtle));
  border-radius: 14px;
  background: var(--rl-accent-soft);
}

.device-label {
  display: block;
  margin-bottom: 4px;
  color: var(--text-muted);
  font-size: 10.5px;
}

.device-code {
  font-size: 24px;
  letter-spacing: 0.14em;
  color: var(--accent);
}

.device-expiry {
  color: var(--text-muted);
  font-size: 10.5px;
}

.device-status {
  display: flex;
  align-items: center;
  gap: 7px;
  margin-top: 10px;
  color: var(--text-secondary);
  font-size: 11px;
}

.status-dot {
  width: 7px;
  height: 7px;
  flex-shrink: 0;
  border-radius: 999px;
  background: var(--text-muted);
  opacity: 0.55;
}

.status-dot.live {
  background: var(--accent);
  opacity: 1;
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 13%, transparent);
  animation: status-pulse 1.6s ease-in-out infinite;
}

.account-blocked-card {
  border-color: color-mix(in srgb, var(--accent) 26%, var(--border-subtle));
  background: color-mix(in srgb, var(--accent) 4%, var(--bg-card-solid));
}

.blocked-message {
  margin-top: 12px;
  padding: 10px 12px;
  border-radius: 9px;
  background: color-mix(in srgb, var(--accent) 6%, transparent);
  color: var(--text-secondary);
  font-size: 11px;
  line-height: 1.7;
}

.blocked-actions {
  display: flex;
  align-items: center;
  gap: 9px;
  flex-wrap: wrap;
  margin-top: 12px;
}

@keyframes status-pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.45; }
}

@media (max-width: 900px) {
  .account-grid {
    grid-template-columns: 1fr;
  }

  .account-mode-card {
    align-items: flex-start;
    flex-direction: column;
  }

  .account-header {
    align-items: flex-start;
    flex-direction: column;
  }
}
</style>
