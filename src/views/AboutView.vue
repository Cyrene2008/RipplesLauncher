<script setup lang="ts">
import { computed } from 'vue'
import { FluentButton, FluentCard, FluentIcon, FluentInfoBar } from 'vue-fluent-widgets'
import { bridge } from '@/lib/bridge'
import { useAppStore } from '@/stores/app'
import { useSettingsStore } from '@/stores/settings'

const app = useAppStore()
const settings = useSettingsStore()

const channelLabel = computed(() => {
  if (settings.updateChannel === 'beta') return '偶尔尝鲜'
  if (settings.updateChannel === 'dev') return '走进未完成的路'
  return '稳稳地走'
})

const versionLabel = computed(() => app.appInfo?.version ?? '26.0.0')

const principles = [
  {
    icon: 'folder-20-regular',
    title: '只照顾本地',
    text: '世界、模组、材质、光影、存档……它们都住在你自己的电脑里。人家只负责认路和整理。',
  },
  {
    icon: 'cloud-off-20-regular',
    title: '不替你分发内容',
    text: '游戏本体、模组、材质、光影、数据包和整合包，涟漪都不会带来，也不会替任何内容源做分发。',
  },
  {
    icon: 'arrow-sync-20-regular',
    title: '只更新自己',
    text: '涟漪的更新只关乎它自己。你的世界、你的选择，人家不会悄悄碰。',
  },
  {
    icon: 'hand-left-20-regular',
    title: '把选择留给你',
    text: '要不要启动、用哪个 Java、留多少内存……决定权一直在你手里。人家只是陪着。',
  },
]

const stack = ['Vue 3', 'Vue Router', 'Pinia', 'Rust', 'Tauri 2', 'vue-fluent-widgets']

function open(url: string): void {
  void bridge.openUrl(url)
}
</script>

<template>
  <div class="page page-narrow about-page">
    <section class="about-hero rl-card">
      <div class="about-mark" aria-hidden="true">
        <span class="about-ring ring-a" />
        <span class="about-ring ring-b" />
        <span class="about-ring ring-c" />
        <span class="about-core">RL</span>
      </div>
      <div class="about-copy">
        <div class="about-eyebrow">RIPPLES LAUNCHER · 涟漪启动器</div>
        <h1>把故事留在本地，<br /><span>把明天交还给你。</span></h1>
        <p>
          人家是涟漪，一个只照顾本地世界的启动器。不带来游戏，不带走你的选择，
          只替你把出发前的行囊理好，然后轻轻说一声：可以出发啦。
        </p>
        <div class="about-chips">
          <span class="rl-chip accent">{{ versionLabel }}</span>
          <span class="rl-chip">{{ channelLabel }}</span>
          <span class="rl-chip">{{ app.appInfo?.os ?? 'Windows' }} · {{ app.appInfo?.arch ?? 'x86_64' }}</span>
        </div>
      </div>
    </section>

    <div class="section-title">人家的脾气</div>

    <div class="principle-grid">
      <FluentCard v-for="item in principles" :key="item.title" class="principle-card">
        <div class="principle-icon">
          <FluentIcon :icon="item.icon" :width="19" />
        </div>
        <div>
          <h3>{{ item.title }}</h3>
          <p>{{ item.text }}</p>
        </div>
      </FluentCard>
    </div>

    <div class="section-title">版本的小秘密</div>

    <FluentCard class="version-card">
      <div class="version-line">
        <span class="version-badge">{{ versionLabel }}</span>
        <div>
          <h3>年份 · 大版本 · 小版本</h3>
          <p>
            涟漪按「年份.大版本.小版本」数自己的日子，所以这一页从 26.0.0 开始。
            每过一年，人家就会重新数一次涟漪。
          </p>
        </div>
      </div>
    </FluentCard>

    <div class="section-title">站在谁的肩膀上</div>

    <FluentCard class="stack-card">
      <p class="stack-intro">
        人家不是一个人走到这里的。下面这些小家伙，替人家撑起了页面、状态、窗口和那些轻轻的光。
      </p>
      <div class="stack-chips">
        <span v-for="item in stack" :key="item" class="stack-chip">{{ item }}</span>
      </div>
      <div class="stack-links">
        <FluentButton variant="secondary" size="sm" @click="open('https://vuejs.org')">
          <FluentIcon icon="code-16-regular" :width="14" />
          Vue
        </FluentButton>
        <FluentButton variant="secondary" size="sm" @click="open('https://tauri.app')">
          <FluentIcon icon="window-16-regular" :width="14" />
          Tauri
        </FluentButton>
        <FluentButton variant="secondary" size="sm" @click="open('https://github.com/Cyrene2008/VueFluentWidgets')">
          <FluentIcon icon="color-16-regular" :width="14" />
          vue-fluent-widgets
        </FluentButton>
      </div>
    </FluentCard>

    <div class="section-title">关于参照</div>

    <FluentCard class="reference-card">
      <div class="reference-head">
        <div class="reference-icon">
          <FluentIcon icon="book-open-20-regular" :width="20" />
        </div>
        <div>
          <h3>读过 PCL2 的故事，再用自己的话讲一遍</h3>
          <p>
            人家认真读过 Plain Craft Launcher 2 的页面、交互和功能，再把它们用自己的方式重新写出来。
            没有搬运它的源代码，也没有使用它的素材；涟漪不是 PCL 的官方后续，也不代表它的作者。
          </p>
        </div>
      </div>
      <div class="reference-actions">
        <FluentButton variant="secondary" size="sm" @click="open('https://github.com/Meloong-Git/PCL')">
          <FluentIcon icon="link-16-regular" :width="14" />
          去看看 PCL
        </FluentButton>
      </div>
    </FluentCard>

    <FluentInfoBar
      severity="warning"
      title="写在最后的边界"
      message="涟漪不提供游戏本体、模组、材质、光影、数据包或整合包的下载，也不代表 Mojang、Microsoft 或 PCL 作者。是否拥有和使用某个世界，始终取决于你自己。"
      :closable="false"
      class="about-notice"
    />

    <div class="about-footer">
      <span>RipplesLauncher {{ versionLabel }}</span>
      <span class="about-dot">·</span>
      <span>把每一次启程，留在自己的记忆里。</span>
    </div>
  </div>
</template>

<style scoped>
.about-page {
  padding-bottom: 42px;
}

.about-hero {
  position: relative;
  display: flex;
  align-items: center;
  gap: 30px;
  padding: 34px 38px;
  overflow: hidden;
  border-radius: 22px;
  background:
    radial-gradient(circle at 82% 20%, color-mix(in srgb, var(--accent) 14%, transparent), transparent 36%),
    radial-gradient(circle at 8% 100%, rgba(232, 93, 158, 0.07), transparent 34%),
    color-mix(in srgb, var(--bg-card-solid) 88%, transparent);
  border: 1px solid color-mix(in srgb, var(--accent) 16%, var(--border-strong));
}

.about-mark {
  position: relative;
  flex: 0 0 150px;
  height: 150px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.about-ring {
  position: absolute;
  border-radius: 999px;
  border: 1px solid color-mix(in srgb, var(--accent) 30%, transparent);
}

.ring-a {
  width: 96px;
  height: 96px;
}

.ring-b {
  width: 128px;
  height: 128px;
  opacity: 0.45;
}

.ring-c {
  width: 156px;
  height: 156px;
  opacity: 0.2;
}

.about-core {
  width: 76px;
  height: 76px;
  border-radius: 24px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: #fff;
  font-family: var(--font-display);
  font-size: 22px;
  font-weight: 700;
  letter-spacing: -0.5px;
  background: linear-gradient(145deg, color-mix(in srgb, var(--accent) 86%, #fff 14%), color-mix(in srgb, var(--accent) 46%, #ffd4e8 54%));
  box-shadow: 0 20px 44px -20px color-mix(in srgb, var(--accent) 70%, transparent);
  transform: rotate(-5deg);
}

.about-copy {
  flex: 1;
  min-width: 0;
}

.about-eyebrow {
  font-size: 10px;
  letter-spacing: 1.8px;
  font-weight: 600;
  color: var(--text-muted);
}

.about-copy h1 {
  margin-top: 9px;
  font-family: var(--font-display);
  font-size: clamp(27px, 3.6vw, 40px);
  line-height: 1.2;
  letter-spacing: -1px;
  font-weight: 650;
  color: var(--text-primary);
}

.about-copy h1 span {
  color: var(--accent);
}

.about-copy p {
  max-width: 660px;
  margin-top: 12px;
  font-size: 13px;
  line-height: 1.85;
  color: var(--text-secondary);
}

.about-chips {
  display: flex;
  gap: 7px;
  margin-top: 16px;
  flex-wrap: wrap;
}

.principle-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.principle-card {
  padding: 0;
}

.principle-card :deep(.fluent-card-content) {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  padding: 17px;
}

.principle-icon {
  width: 36px;
  height: 36px;
  border-radius: 11px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: var(--rl-accent-soft);
  color: var(--accent);
  flex-shrink: 0;
}

.principle-card h3,
.version-card h3,
.reference-card h3 {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-primary);
}

.principle-card p,
.version-card p,
.reference-card p {
  margin-top: 5px;
  font-size: 11.5px;
  line-height: 1.75;
  color: var(--text-muted);
}

.version-card {
  padding: 18px 20px;
}

.version-line {
  display: flex;
  align-items: flex-start;
  gap: 16px;
}

.version-badge {
  flex-shrink: 0;
  padding: 6px 10px;
  border-radius: 9px;
  background: var(--rl-accent-soft);
  border: 1px solid color-mix(in srgb, var(--accent) 22%, transparent);
  color: var(--accent);
  font-family: var(--font-num);
  font-size: 18px;
  font-weight: 650;
}

.stack-card,
.reference-card {
  padding: 18px 20px;
}

.stack-intro {
  font-size: 12px;
  line-height: 1.8;
  color: var(--text-secondary);
}

.stack-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 7px;
  margin-top: 13px;
}

.stack-chip {
  padding: 5px 9px;
  border-radius: 7px;
  background: var(--bg-code);
  border: 1px solid var(--border-subtle);
  color: var(--text-secondary);
  font-size: 10.5px;
}

.stack-links {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 14px;
}

.reference-head {
  display: flex;
  align-items: flex-start;
  gap: 12px;
}

.reference-icon {
  width: 38px;
  height: 38px;
  border-radius: 11px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: color-mix(in srgb, var(--rl-pink) 13%, transparent);
  color: color-mix(in srgb, var(--rl-pink) 70%, var(--text-primary));
  flex-shrink: 0;
}

.reference-actions {
  display: flex;
  justify-content: flex-end;
  margin-top: 12px;
}

.about-notice {
  margin-top: 16px;
}

.about-footer {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  margin-top: 26px;
  color: var(--text-muted);
  font-size: 10.5px;
  opacity: 0.8;
}

.about-dot {
  opacity: 0.45;
}

@media (max-width: 900px) {
  .about-hero {
    flex-direction: column;
    align-items: flex-start;
    padding: 26px 22px;
  }

  .about-mark {
    flex-basis: 110px;
    height: 110px;
    align-self: center;
  }

  .principle-grid {
    grid-template-columns: minmax(0, 1fr);
  }

  .version-line {
    flex-direction: column;
  }
}
</style>
