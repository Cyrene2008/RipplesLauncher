<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { FluentButton, FluentCard, FluentIcon } from 'vue-fluent-widgets'
import SideDock from '@/components/SideDock.vue'
import brandIcon from '@/assets/brand/cyrene-full.png'
import { bridge } from '@/lib/bridge'

const router = useRouter()
const active = ref('help')

const items = [
  { id: 'help', label: '帮助', icon: 'question-circle-20-regular' },
  { id: 'about', label: '关于人家', icon: 'info-20-regular' },
  { id: 'toolbox', label: '百宝箱', icon: 'toolbox-20-regular' },
  { id: 'feedback', label: '反馈', icon: 'chat-20-regular' },
]

const title = computed(() => items.find((item) => item.id === active.value)?.label ?? '更多')

function go(path: string): void {
  void router.push(path)
}

function openFeedback(): void {
  void bridge.openUrl('https://github.com/Cyrene2008')
}
</script>

<template>
  <div class="more-shell">
    <SideDock v-model="active" title="更多" :items="items" />

    <div class="more-content">
      <header class="more-head">
        <div class="more-eyebrow">MORE · 需要的时候再翻</div>
        <h1>{{ title }}</h1>
        <p>这里放着说明书、工具和一点关于她的事。</p>
      </header>

      <Transition name="dock-swap" mode="out-in">
        <div :key="active" class="more-section">
      <template v-if="active === 'help'">
        <div class="card-grid">
          <FluentCard class="help-card">
            <FluentIcon icon="book-20-regular" :width="20" />
            <h2>第一次出发</h2>
            <p>先选一个本地世界，再挑 Java，最后按「出发吧」。人家不会替你带来游戏内容。</p>
          </FluentCard>
          <FluentCard class="help-card">
            <FluentIcon icon="folder-20-regular" :width="20" />
            <h2>整理行囊</h2>
            <p>Mod、资源包、光影包和数据包都可以在世界详情里启停、批量整理或移入回收站。</p>
          </FluentCard>
          <FluentCard class="help-card">
            <FluentIcon icon="document-text-20-regular" :width="20" />
            <h2>世界没有醒来</h2>
            <p>去「心跳」看看日志尾部；启动失败时，人家会把能读到的线索轻轻摆出来。</p>
          </FluentCard>
        </div>
        <div class="more-actions">
          <FluentButton variant="secondary" @click="go('/logs')">
            <FluentIcon icon="document-text-20-regular" :width="15" />
            打开心跳
          </FluentButton>
          <FluentButton variant="subtle" @click="go('/instances')">
            <FluentIcon icon="apps-list-20-regular" :width="15" />
            去世界页
          </FluentButton>
        </div>
      </template>

      <template v-else-if="active === 'about'">
        <FluentCard class="about-card">
          <div class="about-mark">
            <img :src="brandIcon" alt="" />
          </div>
          <div>
            <div class="panel-kicker">RIPPLES LAUNCHER</div>
            <h2>涟漪启动器 · 26.0.0</h2>
            <p>
              一个本地优先的 Minecraft 启动器。只照顾你电脑里已经存在的世界，不带来游戏内容；
              官方登录、第三方认证和离线档案各自安静地走。
            </p>
            <div class="more-actions">
              <FluentButton variant="secondary" @click="go('/about')">看看完整关于页</FluentButton>
              <FluentButton variant="subtle" @click="openFeedback">在 GitHub 找到人家</FluentButton>
            </div>
          </div>
        </FluentCard>
      </template>

      <template v-else-if="active === 'toolbox'">
        <div class="card-grid">
          <FluentCard class="help-card">
            <FluentIcon icon="task-list-20-regular" :width="20" />
            <h2>任务</h2>
            <p>扫描、整理、导入和导出时留下的脚步，都能在这里看到。</p>
            <FluentButton variant="secondary" size="sm" @click="go('/tasks')">打开任务</FluentButton>
          </FluentCard>
          <FluentCard class="help-card">
            <FluentIcon icon="document-text-20-regular" :width="20" />
            <h2>心跳</h2>
            <p>日志尾部、启动阶段和崩溃报告，都在这一页呼吸。</p>
            <FluentButton variant="secondary" size="sm" @click="go('/logs')">打开心跳</FluentButton>
          </FluentCard>
          <FluentCard class="help-card">
            <FluentIcon icon="person-20-regular" :width="20" />
            <h2>账号</h2>
            <p>离线、微软正版和第三方认证，三条路各自独立。</p>
            <FluentButton variant="secondary" size="sm" @click="go('/account')">打开账号</FluentButton>
          </FluentCard>
        </div>
      </template>

      <template v-else>
        <FluentCard class="feedback-card">
          <div class="feedback-icon">
            <FluentIcon icon="chat-20-regular" :width="24" />
          </div>
          <h2>有话想告诉她？</h2>
          <p>去 GitHub 留下一条消息就好。人家会慢慢读，不着急。</p>
          <FluentButton variant="primary" @click="openFeedback">
            <FluentIcon icon="open-20-regular" :width="15" />
            打开 GitHub
          </FluentButton>
        </FluentCard>
      </template>
        </div>
      </Transition>
    </div>
  </div>
</template>

<style scoped>
.more-shell {
  display: flex;
  height: 100%;
  min-height: 0;
  overflow: hidden;
}

.more-content {
  flex: 1;
  min-width: 0;
  min-height: 0;
  overflow-x: hidden;
  overflow-y: auto;
  padding: 28px 32px 40px;
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.more-section {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.more-content > * {
  flex-shrink: 0;
}

.more-eyebrow {
  color: var(--accent);
  font-size: 10px;
  font-weight: 650;
  letter-spacing: 0.16em;
}

.more-head h1 {
  margin: 6px 0 5px;
  font-size: 28px;
  font-weight: 700;
  color: var(--text-primary);
}

.more-head p {
  color: var(--text-muted);
  font-size: 12.5px;
}

.card-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 14px;
}

.help-card {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 9px;
  padding: 20px;
  color: var(--accent);
}

.help-card h2 {
  margin: 2px 0 0;
  color: var(--text-primary);
  font-size: 15px;
}

.help-card p {
  flex: 1;
  color: var(--text-muted);
  font-size: 11.5px;
  line-height: 1.75;
}

.more-actions {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

.about-card {
  display: flex;
  gap: 22px;
  padding: 24px;
  align-items: flex-start;
}

.about-mark {
  width: 92px;
  height: 92px;
  flex-shrink: 0;
  border-radius: 22px;
  overflow: hidden;
  background: var(--rl-accent-soft);
}

.about-mark img {
  width: 100%;
  height: 100%;
  object-fit: contain;
}

.about-card h2 {
  margin: 4px 0 8px;
  color: var(--text-primary);
  font-size: 18px;
}

.about-card p {
  max-width: 640px;
  color: var(--text-muted);
  font-size: 12px;
  line-height: 1.8;
}

.feedback-card {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 10px;
  padding: 28px;
}

.feedback-icon {
  width: 52px;
  height: 52px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 16px;
  background: var(--rl-accent-soft);
  color: var(--accent);
}

.feedback-card h2 {
  margin: 0;
  color: var(--text-primary);
  font-size: 17px;
}

.feedback-card p {
  color: var(--text-muted);
  font-size: 12px;
}

@media (max-width: 900px) {
  .card-grid {
    grid-template-columns: 1fr;
  }

  .about-card {
    flex-direction: column;
  }
}

@media (max-width: 640px) {
  .more-content {
    padding: 20px 16px 30px;
  }
}
</style>
