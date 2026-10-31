# rl.cyrene.hk 上线手册

> 交接给 Hermes。目标是把 RipplesLauncher 的公开介绍页部署到 **https://rl.cyrene.hk/**，用于项目介绍、隐私说明，以及 Mojang AppID 审核表第 7 项（Associated website or domain）。

## 0. 给 Hermes 的备注

- **页面就按我们昨天做的「昔枢 API 落地页」那个路子来。** 同样的节奏、留白、卡片层级和 Fluent 细节，不要另起一套视觉。
- 组件库固定使用 **[`vue-fluent-widgets`](https://github.com/Cyrene2008/VueFluentWidgets)**（当前 `1.0.3`）。你知道它怎么用，这里不再重复组件 API，只给 RL 的主题 token、内容、状态边界和部署步骤。
- 不要换成 Element Plus、Vuetify、Ant Design 或 Tailwind UI；不要引入第二套图标体系。
- 主题强制浅色桃粉；**不做暗色模式、不做跟随系统**。
- 站点是公开的，**不要**把启动器源码、client id、tenant id、token、邮箱或服务器凭据放进页面或公开仓库。
- 文案以 [`docs/site/copy.ts`](copy.ts) 为准。里面有中文正文和一段英文的 Mojang 审核摘要。

---

## 1. 验收目标

上线后，下面这些必须同时成立：

- `https://rl.cyrene.hk/` 可直接打开，不需要登录，不被 Cloudflare Access 拦住。
- 页面是 **Vue 3 + Vite + TypeScript + vue-fluent-widgets**，浅色桃粉、WinUI 3 / Fluent 质感。
- 首屏能看懂：RL 是什么、只照顾本地世界、不提供游戏内容。
- 「三条路」写清楚：正版登录（接入中 / 等 Mojang 白名单）、离线模式（已支持）、第三方认证（接入中）。
- 有 `/privacy`（隐私说明）和 `/terms`（使用边界）。
- 有英文审核摘要 `#reviewers`，审核人员能直接读到。
- 没有不实声明：**正版登录没有过审前，不能写“已支持”或“登录成功”**。
- 移动端 390px 宽不横向溢出；键盘可操作；尊重 `prefers-reduced-motion`。
- 有安全响应头；无第三方统计；无外部字体/CDN。
- AppID 审核表第 7 项可以填 **`https://rl.cyrene.hk/`**。

---

## 2. 域名、账号与交接物

| 项目 | 值 |
|---|---|
| 域名 | `rl.cyrene.hk` |
| DNS / 代理 | Cloudflare，zone `cyrene.hk` |
| 源站 | 云服务器（Ubuntu 22.04/24.04），Caddy 监听 `127.0.0.1:8080` |
| 公网入口 | **Cloudflare Tunnel**（推荐，不开 80/443） |
| 备选托管 | Cloudflare Pages（静态站，无服务器） |
| 组件库 | `vue-fluent-widgets@1.0.3` |
| 构建 | Bun + Vite，产物 `dist/` |
| 文案 | [`docs/site/copy.ts`](copy.ts) |

Hermes 需要准备：

- Cloudflare API Token，建议最小权限：
  - `Zone:Read`
  - `DNS:Edit`
  - `Zone Settings:Edit`
  - `Account:Cloudflare Tunnel:Edit`（走 Tunnel）
  - `Account:Cloudflare Pages:Edit`（走 Pages 备选）
- `CLOUDFLARE_ACCOUNT_ID`、`CF_ZONE_ID`（`cyrene.hk` 的 Zone ID）。
- 云服务器 SSH 权限与 `sudo`。
- GitHub CLI 已登录（用于可选的站点仓库/CI）。
- **不要**把 token 写进 `.env` 后提交；用 shell 环境变量或服务器上的 secret 管理。

---

## 3. 设计规范（RL 的桃粉外壳）

### 3.1 主题与组件

```ts
// App.vue
<FluentTheme
  theme="light"
  material="mica"
  accent-color="#e85d9e"
  locale="zh-CN"
>
  <RouterView />
</FluentTheme>
```

- `theme="light"` 是硬要求；不要再放“跟随系统/暗色”开关。
- `index.html` 加 `<meta name="color-scheme" content="light" />`。
- 全局 CSS 加 `:root { color-scheme: light; }`。
- 不要在 `@media (prefers-color-scheme: dark)` 里改色。
- 组件使用：`FluentTheme`、`FluentCard`、`FluentButton`、`FluentIcon`、`FluentInfoBar`、`FluentDivider`、`FluentHyperlinkButton`。导航和页脚用原生语义标签即可，不必强行套 `FluentNavigationView`。
- 导入一次 `vue-fluent-widgets/style.css`，再导入站点自己的 `styles.css`。

### 3.2 色板

| Token | 色值 | 用途 |
|---|---|---|
| `--rl-bg` | `#fff8fb` | 页面底色，浅桃粉 |
| `--rl-bg-deep` | `#fff0f6` | 次级底色、页脚 |
| `--rl-card` | `rgba(255,255,255,.86)` | 卡片 |
| `--rl-ink` | `#3a2633` | 主文字，深梅色 |
| `--rl-ink-soft` | `#6f5564` | 正文次级 |
| `--rl-ink-muted` | `#8d7180` | 注释、页脚 |
| `--rl-pink` | `#e85d9e` | 主强调色，和启动器一致 |
| `--rl-pink-deep` | `#c9437f` | 链接 hover、深强调 |
| `--rl-coral` | `#f39a76` | 桃色 |
| `--rl-lavender` | `#a78bfa` | 薰衣草紫 |
| `--rl-cyan` | `#7ed6e8` | 她眼睛里的浅青，少量点缀 |
| `--rl-border` | `rgba(232,93,158,.14)` | 卡片描边 |
| `--rl-shadow` | `0 24px 64px -40px rgba(94,44,78,.42)` | 卡片阴影 |

**用量比例**：约 80% 浅桃粉/白，15% 粉色强调，5% 渐变/紫/青。不要把所有卡片都做成渐变；渐变只用在首屏标题、主按钮、细线和小面积光斑。

### 3.3 涟宝渐变

“涟宝渐变”以启动器的粉色 `#e85d9e` 和浅青 `#7ed6e8` 为锚点，经过桃色与薰衣草紫。定义成两个 token：

```css
:root {
  /* 装饰用，颜色更亮 */
  --rl-ripple: linear-gradient(
    120deg,
    #e85d9e 0%,
    #ff9ec4 24%,
    #ffc3a0 48%,
    #c9a7ff 72%,
    #8ed8e8 100%
  );

  /* 文字用，压深一档，保证在浅底上的可读性 */
  --rl-ripple-text: linear-gradient(
    120deg,
    #c9437f 0%,
    #e85d9e 28%,
    #d97757 58%,
    #7c5bd6 100%
  );

  /* 大面积柔和背景 */
  --rl-ripple-soft: linear-gradient(
    135deg,
    rgba(232, 93, 158, 0.16),
    rgba(255, 195, 160, 0.14) 45%,
    rgba(201, 167, 255, 0.14) 75%,
    rgba(142, 216, 232, 0.12)
  );
}
```

使用位置：

1. 首屏大标题：`background: var(--rl-ripple-text); -webkit-background-clip: text; color: transparent;`
2. 主 CTA 按钮：`background: var(--rl-ripple);` 白色文字，hover 轻微上浮。
3. 区块小标题前的 18px 渐变短线。
4. 首屏背景两三个低透明度模糊光斑（粉/桃/紫/青），不要铺满。
5. 卡片顶部 2px 渐变描边，最多用在“三条路”三张卡上。

不要用在正文段落、表格、页脚小字、图标填充上。

### 3.4 字体、圆角、阴影

- 字体：`"Segoe UI", "Microsoft YaHei", system-ui, sans-serif`。不要引入 Google Fonts 或外部字体。
- 标题：600/700；首屏 H1 约 `clamp(44px, 6vw, 76px)`，行高 1.08，字距 `-0.04em`。
- 正文：15–17px，行高 1.75；不要用小于 12px 的正文。
- 卡片圆角 18–22px；按钮圆角 10–12px；胶囊 999px。
- 卡片阴影只用 `--rl-shadow`，hover 上浮 `translateY(-3px)`，不要发光过度。
- 最大内容宽度 1180px；左右留白 `clamp(20px, 5vw, 64px)`。

### 3.5 动效与可访问性

- 首屏光斑可做 12–18s 的缓慢漂移；卡片进入可做一次 `fade-up`。
- `@media (prefers-reduced-motion: reduce)` 下关闭所有动画和平滑滚动。
- 所有可点击元素有 `:focus-visible` 焦点环：`outline: 2px solid var(--rl-pink); outline-offset: 3px;`。
- 图片有 `alt`；装饰图 `aria-hidden="true"`。
- 对比度：正文 `#3a2633` / `#fff8fb`；次级 `#6f5564` / `#fff8fb`；不要用浅粉写长段正文。
- 移动端导航不要藏成无法打开的汉堡；可以直接折行或只保留“首页 / 审核摘要 / 隐私”。

---

## 4. 页面结构

参考昔枢 API 落地页的节奏：**首屏 → 能力 → 三条路 → 状态 → 边界 → FAQ → 英文审核摘要 → 页脚**。

### 4.1 Header

- 左侧：昔涟头像（`/icon.png`，27–32px，圆角 9px）+ `RipplesLauncher` + 小字 `涟漪启动器`。
- 中间/右侧：`她能做什么`、`三条路`、`现在`、`边界`、`FAQ`。
- 右侧：`For reviewers` 锚点到 `#reviewers`；`GitHub` 链接到 `https://github.com/Cyrene2008`。
- 背景：半透明白 + `backdrop-filter: blur(18px)`；滚动后加一条淡粉底边。
- 不要放“登录/注册”按钮；这是介绍页，不是控制台。

### 4.2 Hero

文案见 [`copy.ts`](copy.ts) 的 `hero`：

- eyebrow：`RIPPLES LAUNCHER · 本地优先`
- H1：`把故事留在本地，` / `把明天交还给你。`（两行，渐变文字）
- lead：只照顾本地世界，不带来游戏内容。
- 两个按钮：`看看她能做什么`（锚点到 `#features`）、`阅读边界`（锚点到 `#boundary`）。
- 三个小胶囊：`本地优先`、`WinUI 3 / Fluent`、`正版登录接入中`。
- 右侧：一个“窗口”卡片，里面放启动器首页截图（`/screenshots/home.png`），外面浮两个小状态：
  - 上：`官方登录 · 等 Mojang 放行`（wait 色）
  - 下：`离线模式 · 可用`（ok 色）
- 首屏底部一行小字：不提供游戏本体/模组/材质/光影/数据包/整合包/Java 下载。

> 截图由 Cyrene 提供；如果没有新截图，先用启动器首页截图，不要用 PCL2 的截图。

### 4.3 她能做什么（`#features`）

六张 `FluentCard`，3 列（平板 2 列，手机 1 列）。每张卡：

- 左上 `FluentIcon`（20px，粉色）
- 右上小胶囊标签（`本地实例` / `模组与资源` / ……）
- 标题 + 两行正文

内容见 `copy.ts` 的 `features`。卡片之间留 18–22px，不要做成六张一模一样的白块；可以让第 2、5 张带一点 `--rl-ripple-soft` 底色，形成呼吸。

### 4.4 三条路（`#modes`）

三张卡，是页面的核心：

1. **正版登录**：状态胶囊“接入中 · 等 Mojang 白名单”（wait 色）
2. **离线模式**：状态胶囊“已支持”（ok 色）
3. **第三方认证**：状态胶囊“接入中”（doing 色）

每张卡包含：图标、标题、状态、正文、3 条 bullet。内容见 `copy.ts` 的 `modes`。三张卡顶部用 2px 涟宝渐变描边；卡与卡之间不要用箭头强行串联，它们是并列的三条路。

下方一行小字（`modeNote`）：三条路互不替代。

### 4.5 现在走到哪（`#status`）

一条纵向时间线或 2×4 的状态网格。每一项是：

- 左侧状态点（ok / doing / wait 三色）
- 标题 + 状态文字
- 一行细节

内容见 `copy.ts` 的 `status`。**必须保留的真实状态**：

- `Microsoft → Xbox → XSTS`：已验证
- `Minecraft Services`：等 AppID 白名单（当前 403 `Invalid app registration`）
- 启动器内正版登录入口：接入中
- 签名自更新：未开始

不要把这几个状态改成“已完成”来让页面好看。

### 4.6 边界（`#boundary`）

三张卡：不带来游戏内容、不收集遥测、不是官方也不冒充。内容见 `copy.ts` 的 `boundaries`。这一段的语气要稳，不要写成免责声明长文；每张卡 2–3 行。

### 4.7 FAQ（`#faq`）

5 条，`FluentExpander` 或原生 `<details>` 都可以。问题见 `copy.ts` 的 `faqs`。重点：

- 现在不能用正版登录，原因是 AppID 白名单。
- 离线模式不调用 Mojang API，也不用于绕过正版服务器。
- 和 PCL2 是行为参照，不是官方后续。

### 4.8 英文审核摘要（`#reviewers`）

放在 FAQ 之后、页脚之前。用一张略深的桃粉卡片，标题 `For Mojang AppID Review`，正文用 `copy.ts` 的 `reviewer.paragraphs`。这段是给 Mojang 审核人员看的，必须保留以下事实：

- local-first launcher，不分发游戏文件/模组/Java/账号。
- 官方登录用 Microsoft OAuth device code flow，正在接入；设计上会通过官方 Minecraft Services entitlements 校验所有权，不绕过认证。
- 离线模式不调用 Mojang 服务；第三方认证走 authlib-injector。
- 当前链路到 XSTS 成功，Minecraft Services 还在等 AppID 白名单。
- 站点不收集分析数据；隐私页 `/privacy`。

不要在这段里写“official login is supported”或“approved by Mojang”。

### 4.9 页脚

- 左：`把故事留在本地，把明天交还给你。`
- 中：`隐私说明`、`使用边界`、`For reviewers`、`GitHub`
- 右：`v26.0.0 · 2026`、`独立项目 · 不是 Mojang / Microsoft 官方产品`
- 不要放备案号（如果以后有，再按实际填）；不要放假客服/QQ 群。

---

## 5. 技术实现

### 5.1 项目

建议独立于启动器仓库，建一个只放站点的目录/仓库（不要把启动器源码一起公开）：

```bash
# 任选其一
bun create vite rl-site --template vue-ts
# 或复制团队现有的 Vue 3 + Vite 模板
cd rl-site
bun add vue-fluent-widgets@1.0.3 vue-router
```

`main.ts`：

```ts
import { createApp } from 'vue'
import { addCollection } from '@iconify/vue'
import fluentIcons from './fluent-icons.json'
import App from './App.vue'
import router from './router'
import 'vue-fluent-widgets/style.css'
import './styles.css'

addCollection(fluentIcons as Parameters<typeof addCollection>[0])
createApp(App).use(router).mount('#app')
```

- `fluent-icons.json` 只放页面用到的图标，**不要**把 `@iconify-json/fluent` 的 12MB 全量图标打进包。可以直接复用启动器仓库的 `scripts/build-icons.mjs`，把扫描目录改成站点 `src`。
- 路由：`/`、`/privacy`、`/terms`；`createWebHistory()`；服务器做 SPA fallback。
- 如果只是想先上线一页，也可以把 `/privacy`、`/terms` 做成独立的静态 HTML；但不要再引入第二套样式。

### 5.2 文案

直接使用 [`copy.ts`](copy.ts)。它是文案源，不是构建目标；Hermes 可以把数组复制进 Vue 页面，或改写成 `const features = [...]`。

### 5.3 SEO / 分享

`index.html` 至少包含：

```html
<meta name="description" content="..." />
<meta name="color-scheme" content="light" />
<meta property="og:type" content="website" />
<meta property="og:title" content="RipplesLauncher · 涟漪启动器" />
<meta property="og:description" content="..." />
<meta property="og:url" content="https://rl.cyrene.hk/" />
<meta property="og:image" content="https://rl.cyrene.hk/og.png" />
<link rel="canonical" href="https://rl.cyrene.hk/" />
<link rel="icon" type="image/png" href="/icon.png" />
```

`public/` 放：

- `icon.png`（512×512 或 1024×1024）
- `og.png`（1200×630，浅桃粉底 + 图标 + 标题）
- `robots.txt`：`User-agent: *` / `Allow: /`
- `sitemap.xml`：`/`、`/privacy`、`/terms`

### 5.4 构建

```bash
bun install --frozen-lockfile
bun run build
# dist/
```

---

## 6. 部署（主方案：云服务器 + Cloudflare Tunnel + Caddy）

### 6.1 为什么用 Tunnel

- 不用在云服务器上开 80/443，减少攻击面。
- Cloudflare 边缘负责 TLS 和 DDoS；源站只监听 `127.0.0.1:8080`。
- 不需要在服务器上申请 Let's Encrypt 证书，也不怕 Cloudflare 代理导致 HTTP-01 失败。

### 6.2 Cloudflare 侧

1. Cloudflare Dashboard → **Zero Trust** → **Networks** → **Tunnels** → **Create a tunnel**。
2. 选 **Cloudflared**，命名 `rl-cyrene-hk`。
3. 复制 connector token（只显示一次，别贴到聊天/仓库）。
4. 在 **Public Hostname** 添加：
   - Subdomain: `rl`
   - Domain: `cyrene.hk`
   - Service: `http://127.0.0.1:8080`
5. 保存后，Cloudflare 会自动创建 `rl` 的 CNAME，指向 `<tunnel-id>.cfargotunnel.com`，并保持 Proxied（橙色云）。
6. SSL/TLS → Overview：**Full (strict)**；Edge Certificates → **Always Use HTTPS** 打开。
7. 如果开 HSTS：先 `max-age=15552000`，确认所有子域都 HTTPS 后再考虑 `includeSubDomains`/`preload`。
8. **不要**给 `rl.cyrene.hk` 开 Cloudflare Access；审核人员必须能匿名打开。

### 6.3 服务器侧

```bash
# Ubuntu 22.04/24.04，SSH 登录后
sudo apt update
sudo apt install -y caddy rsync curl unzip

# Bun（如果服务器上还没有）
curl -fsSL https://bun.sh/install | bash
export PATH="$HOME/.bun/bin:$PATH"

# 目录
sudo mkdir -p /srv/rl.cyrene.hk/releases
sudo chown -R "$USER":caddy /srv/rl.cyrene.hk
sudo chmod -R g+rX /srv/rl.cyrene.hk
```

> 如果 `caddy` 组不存在，先 `sudo apt install caddy` 或 `getent group caddy` 确认。部署用户需要对 `releases` 有写权限，Caddy 需要读权限。

### 6.4 Caddyfile

`/etc/caddy/Caddyfile`：

```caddyfile
:8080 {
    root * /srv/rl.cyrene.hk/current
    encode zstd gzip
    try_files {path} /index.html
    file_server

    header {
        X-Content-Type-Options "nosniff"
        Referrer-Policy "strict-origin-when-cross-origin"
        Permissions-Policy "camera=(), microphone=(), geolocation=()"
        Content-Security-Policy "default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; script-src 'self'; font-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'"
        -Server
    }

    @assets path /assets/*
    header @assets Cache-Control "public, max-age=31536000, immutable"
    header /index.html Cache-Control "no-cache"
}
```

```bash
sudo caddy validate --config /etc/caddy/Caddyfile
sudo systemctl reload caddy
```

> 如果站点是纯静态多页而不是 SPA，去掉 `try_files {path} /index.html`；如果用了 Vue Router，保留。

### 6.5 安装 Tunnel connector

在服务器上执行 Cloudflare 给的 connector token：

```bash
sudo cloudflared service install <TUNNEL_TOKEN>
sudo systemctl status cloudflared --no-pager
```

如果服务器没有 `cloudflared`：

```bash
# Debian/Ubuntu
curl -fsSL https://pkg.cloudflare.com/cloudflare-main.gpg | sudo tee /usr/share/keyrings/cloudflare-main.gpg >/dev/null
echo "deb [signed-by=/usr/share/keyrings/cloudflare-main.gpg] https://pkg.cloudflare.com/cloudflared any main" | sudo tee /etc/apt/sources.list.d/cloudflared.list
sudo apt update && sudo apt install -y cloudflared
```

### 6.6 发布

```bash
# 本地/构建机
cd rl-site
bun install --frozen-lockfile
bun run build

RELEASE="$(date +%Y%m%d%H%M%S)"
ssh <user>@<server> "mkdir -p /srv/rl.cyrene.hk/releases/$RELEASE"
rsync -az --delete dist/ <user>@<server>:/srv/rl.cyrene.hk/releases/$RELEASE/
ssh <user>@<server> "ln -sfn /srv/rl.cyrene.hk/releases/$RELEASE /srv/rl.cyrene.hk/current && sudo systemctl reload caddy"
```

第一次发布后检查：

```bash
curl -I https://rl.cyrene.hk/
curl -s https://rl.cyrene.hk/ | head
```

如果 HTML 被 Cloudflare 缓存了旧版本：

```bash
# Dashboard → Caching → Purge Cache → Purge Everything（或只 purge URL）
```

建议在 Cloudflare 加一条 Cache Rule：`rl.cyrene.hk/*` 的 HTML 走 `Bypass cache`；`/assets/*` 走 `Cache eligible`，Edge TTL 1 年。Vite 的 `assets` 文件名带 hash，可以放心长缓存。

### 6.7 备选 A：公网 IP + Caddy 直接 TLS

如果不用 Tunnel：

1. Cloudflare DNS：`A rl` → 服务器公网 IP，Proxied。
2. 防火墙开 80/443。
3. Cloudflare 生成 **Origin Certificate**，放到 `/etc/ssl/cloudflare/`，Caddy：

```caddyfile
rl.cyrene.hk {
    root * /srv/rl.cyrene.hk/current
    encode zstd gzip
    try_files {path} /index.html
    file_server
    tls /etc/ssl/cloudflare/origin.pem /etc/ssl/cloudflare/origin-key.pem
    # 其余 header 同 6.4
}
```

4. SSL/TLS 模式 **Full (strict)**；不要用 Flexible。
5. 证书文件不要进仓库（`.gitignore` 已忽略 `*.pem` / `*.key`）。

### 6.8 备选 B：Cloudflare Pages

如果不想维护服务器，或者 Hermes 想更快上线：

```bash
bun run build
npx wrangler pages deploy dist --project-name ripples-launcher
```

- `CLOUDFLARE_API_TOKEN` 需要 Pages 权限。
- Pages 项目 → Custom domains → 添加 `rl.cyrene.hk`；Cloudflare 会自动处理 DNS。
- 在 `public/_headers` 放安全头（Pages 支持 `_headers`）；在 `public/_redirects` 放 `/* /index.html 200`。
- Pages 的 HTML 默认不缓存；`/assets/*` 可以长缓存。

> 主方案仍是云服务器 + Tunnel；Pages 只作为“今天就想看到页面”的备选。

### 6.9 可选的 GitHub 仓库

如果要把站点放进 GitHub（方便 Hermes/CI）：

```bash
# 在站点目录（不要把启动器源码一起放进去）
git init
git add .
git commit -m "site: RipplesLauncher landing page"
gh repo create Cyrene2008/RipplesLauncher-site --public --source=. --remote=origin --push
```

- 仓库只放站点，不放启动器源码、`.plan/`、密钥、服务器信息。
- 如果接 GitHub Actions，构建命令 `bun install --frozen-lockfile && bun run build`，产物 `dist/`。
- 不想公开源码也可以建 private repo + 手动 `rsync`；审核只看公开站点，不看仓库。

---

## 7. 安全与隐私

- **CSP**：只允许 `self`；图片允许 `self`/`data:`；样式允许 `self` + `'unsafe-inline'`（组件库需要）；脚本只允许 `self`。不要加外部 CDN。
- **响应头**：`X-Content-Type-Options: nosniff`、`Referrer-Policy: strict-origin-when-cross-origin`、`Permissions-Policy`、`frame-ancestors 'none'`。
- **HSTS**：Cloudflare 开；先短 max-age，确认没有 HTTP 子域依赖再延长。
- **无统计**：不装 Google Analytics、Umami、Plausible、Sentry 等；如果以后要装，先更新 `/privacy`。
- **Cookie**：站点自身不写 Cookie；Cloudflare 可能设置必要的安全 Cookie（如 `__cf_bm`），隐私页已按这个口径写。
- **公开页不要放**：client id、tenant id、client secret、refresh token、服务器 IP、SSH 端口、邮箱（除非是公开项目邮箱）。
- **不要开 Cloudflare Access**；审核人员需要匿名访问。
- **不要**把 `dist/` 里的 source map 发上去；Vite 配置 `sourcemap: false`。
- **不要**在页面上放“下载启动器”按钮，直到有签名构建；现在只放介绍和状态。

---

## 8. Mojang AppID 审核表

审核表地址：<https://aka.ms/mce-reviewappid>（Microsoft Forms，标题 **AppID Review**）。

### 8.1 九项问题

1. `I verify that I have read and understood the EULA and all Usage Guidelines` — 必须真读过再选 **Yes**。不要闭眼勾。
2. `Contact Information (Valid email address)` — 必须和 Azure 门户里的技术联系人一致；Hermes 不要自己编。
3. `What type of request is this?` — 选 **New AppID for Approval**。
4. `Application Name` — `RipplesLauncher`。表单说明里禁止包含 Mojang、Minecraft、Microsoft、Live、Xbox、Discord、Hypixel；这个名字没有触犯。
5. `Application ID` — 填 Entra 应用的 **Application (client) ID**（GUID）。由 Cyrene 私下提供；不要写到公开页。
6. `Tenant ID` — 填 Entra 的 **Directory (tenant) ID**。同样私下提供。
7. `Associated website or domain` — 填 **`https://rl.cyrene.hk/`**。必须是公开可访问、无需登录的页面。
8. `Justification` — 用英文，诚实说明：本地优先、不分发游戏内容、官方登录会校验所有权、不绕过认证、当前在等 AppID 白名单。可参考下面这段，按实际进度删改：

```text
RipplesLauncher is a local-first Minecraft: Java Edition launcher for Windows.
It does not distribute game files, mods, Java runtimes, or account credentials.

The official login flow uses Microsoft OAuth 2.0 device code flow and is being
integrated. It is designed to verify game ownership through the official
Minecraft Services entitlements endpoint and to fetch the player profile before
launching. It does not bypass authentication, ownership, or license checks.

Offline mode never calls Mojang services and is intended for local/offline use.
Third-party authentication uses authlib-injector for compatible servers.

The official login flow currently reaches XSTS successfully; the final Minecraft
Services call is awaiting AppID allowlisting. The project's public page is
https://rl.cyrene.hk/ and contains no game content.
```

9. `Any other information that we should be aware of?` — 可选。可以写：项目尚未公开分发；站点只做介绍；没有遥测；联系人是项目所有者。

### 8.2 提交前检查

- [ ] `https://rl.cyrene.hk/` 能匿名打开，且不是 Cloudflare Access 登录页。
- [ ] 页面明确写“正版登录接入中 / 等 AppID 白名单”，没有写“已支持”。
- [ ] 页面没有 client id、tenant id、token、邮箱、服务器信息。
- [ ] `/privacy`、`/terms`、`#reviewers` 可访问。
- [ ] 表单第 2 项邮箱与 Azure 技术联系人一致。
- [ ] 第 5/6 项 GUID 从 Entra 概述复制，不手打。
- [ ] 第 7 项填 `https://rl.cyrene.hk/`。
- [ ] 第 1 项确实读过 EULA / Usage Guidelines。

> 审核按周处理，重复提交不会加速。提交后等邮件；不要每天催。

---

## 9. 上线验收清单

```bash
# DNS / TLS / 状态码
curl -I https://rl.cyrene.hk/
curl -I https://rl.cyrene.hk/privacy
curl -I https://rl.cyrene.hk/terms

# 安全头
curl -sI https://rl.cyrene.hk/ | grep -iE 'content-security-policy|x-content-type-options|referrer-policy|permissions-policy|cache-control'

# 页面内容
curl -s https://rl.cyrene.hk/ | grep -o 'RipplesLauncher' | head
curl -s https://rl.cyrene.hk/privacy | grep -o '隐私' | head

# 资源
curl -I https://rl.cyrene.hk/assets/<hash>.js
```

人工检查：

- [ ] 390×844 手机宽度无横向滚动。
- [ ] 首屏 H1 渐变文字在 Chrome/Edge/Safari 都可读。
- [ ] 三个状态胶囊颜色可区分，但都不是“已支持正版登录”。
- [ ] `#reviewers` 英文段落完整。
- [ ] 页脚 `隐私说明` / `使用边界` / `GitHub` 可点。
- [ ] 没有控制台 404；没有外部字体/CDN 请求。
- [ ] Lighthouse：Performance / Accessibility / Best Practices / SEO 尽量 ≥ 90。
- [ ] `prefers-reduced-motion` 下没有漂移动画。
- [ ] 没有暗色模式残留（强制浅色）。

---

## 10. 回滚与维护

- 每次发布保留 `releases/<timestamp>`，`current` 是软链接。
- 回滚：
  ```bash
  ssh <user>@<server> "ln -sfn /srv/rl.cyrene.hk/releases/<old> /srv/rl.cyrene.hk/current && sudo systemctl reload caddy"
  ```
- Cloudflare 缓存：回滚后 purge 对应 URL 或全量。
- 只保留最近 3–5 个 release；删除旧目录前确认 `current` 不指向它。
- 审核通过后，把 `modes` 里正版登录状态从 `接入中 · 等 Mojang 白名单` 改为 `已支持`；同时更新 `status` 和 FAQ。
- 每次改隐私口径，更新 `/privacy` 的日期。

---

## 11. 禁止事项

1. 不要把正版登录写成“已支持”“已登录”，除非 Mojang 已放行且启动器真的能拿到 Minecraft token。
2. 不要用 PCL2 的截图、图标、字体、文案或代码。
3. 不要用 Minecraft / Mojang / Microsoft / Xbox 的官方 Logo 暗示背书。
4. 不要提供游戏本体、模组、整合包、Java 的下载/镜像。
5. 不要把 client id、tenant id、client secret、token、邮箱、服务器 IP 写进公开页或公开仓库。
6. 不要给 `rl.cyrene.hk` 开 Cloudflare Access。
7. 不要引入第二套 UI 组件库；固定 `vue-fluent-widgets`。
8. 不要做暗色模式；RL 的公开门面就是浅色桃粉。
9. 不要装统计脚本而不改隐私页。
10. 不要为了“好看”把未完成状态改成已完成。

---

## 12. 给 Hermes 的交付清单

- [ ] 拿到 `cyrene.hk` 的 Cloudflare Zone 权限与 Tunnel/Pages 权限。
- [ ] 云服务器 SSH 可用；Caddy、Bun、rsync 安装完成。
- [ ] 按 `copy.ts` 建站，参考昔枢 API 落地页的布局与组件用法。
- [ ] 浅色桃粉 + 涟宝渐变；强制 light；移动端通过。
- [ ] `/privacy`、`/terms`、`#reviewers` 完成。
- [ ] 构建 `dist/`，部署到 `/srv/rl.cyrene.hk/current`。
- [ ] Cloudflare Tunnel 公网主机名 `rl.cyrene.hk` → `http://127.0.0.1:8080`。
- [ ] Full (strict) + Always Use HTTPS；不开 Access。
- [ ] 安全头、缓存规则、`robots.txt`、`sitemap.xml` 完成。
- [ ] `curl -I` 与移动端截图发给 Cyrene。
- [ ] 把 `https://rl.cyrene.hk/` 填进 Mojang 审核表第 7 项。
- [ ] 提交后把表单回执/时间告诉 Cyrene，等周审核。

---

> 这是 RL 的公开门面，不是控制台。它只需要安静地说明：她照顾什么、不带走什么、三条路现在走到哪。剩下的，等 Mojang 放行，再由人家把正版登录真正接上。
