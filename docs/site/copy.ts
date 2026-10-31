// Copy deck for https://rl.cyrene.hk.
// This file is not a build target. Hermes implements the page with vue-fluent-widgets
// and uses these strings as the source of truth for public wording.

export interface Feature {
  icon: string
  tag: string
  title: string
  body: string
}

export interface Mode {
  icon: string
  title: string
  status: string
  tone: 'ok' | 'doing' | 'wait'
  body: string
  bullets: string[]
}

export interface StatusItem {
  label: string
  state: string
  tone: 'ok' | 'doing' | 'wait'
  detail: string
}

export interface Boundary {
  icon: string
  title: string
  body: string
}

export interface Faq {
  q: string
  a: string
}

export const hero = {
  eyebrow: 'RIPPLES LAUNCHER · 本地优先',
  title: ['把故事留在本地，', '把明天交还给你。'],
  lead:
    '涟漪启动器照顾你电脑里的世界：实例、模组、Java、日志。需要新的版本或内容时，她只从官方源把世界带回来。',
  primary: '看看她能做什么',
  secondary: '阅读边界',
  chips: ['本地优先', '官方源下载', '正版登录接入中'],
  windowStatus: '本地世界 · 已就绪',
  floatWait: '官方登录 · 等 Mojang 放行',
  floatOk: '官方源下载 · 加速中',
  note: 'RL 不运营下载服务器，也不做镜像；原版文件来自 Mojang，Mod 来自 Modrinth / CurseForge 的官方源。',
}

export const features: Feature[] = [
  {
    icon: 'window-20-regular',
    tag: '本地实例',
    title: '只认你电脑里的世界',
    body:
      '扫描多个 .minecraft 目录，认出原版、Forge、NeoForge、Fabric、Quilt、OptiFine 与 LiteLoader。每个世界可以单独挑 Java、内存和参数。',
  },
  {
    icon: 'arrow-download-20-regular',
    tag: '官方源下载',
    title: '把原版世界带回来',
    body:
      '版本列表直接读 Mojang 官方源；客户端、库和资源文件校验完成后才放进世界。多个文件一起下载，不经过 RL 的服务器。',
  },
  {
    icon: 'apps-20-regular',
    tag: 'Mod 与整合包',
    title: '两个来源，一起找',
    body:
      'Modrinth 和 CurseForge 会聚合在同一个下载页里：按名称、版本、来源和类型筛选，安装前把前置与版本不合适的地方轻轻指出来。',
  },
  {
    icon: 'document-text-20-regular',
    tag: '心跳与日志',
    title: '跟着日志一起呼吸',
    body:
      '读取 logs/latest.log 的尾部，标记启动阶段，翻出最新崩溃报告。世界卡住的时候，至少知道它停在了哪一页。',
  },
  {
    icon: 'music-note-2-20-regular',
    tag: '个性化',
    title: '留一点自己的样子',
    body:
      '本地背景图、透明度与模糊、本地音乐、世界显示名、收藏与隐藏。都是本机的小事，不会飘到服务器上。',
  },
  {
    icon: 'shield-checkmark-20-regular',
    tag: '边界',
    title: '不托管，也不镜像',
    body:
      'RL 没有下载服务器，也不保存游戏文件。原版来自 Mojang，Mod 来自 Modrinth / CurseForge 的官方源；她只负责选择、校验和安装。',
  },
]

export const modes: Mode[] = [
  {
    icon: 'person-20-regular',
    title: '正版登录',
    status: '接入中 · 等 Mojang 放行',
    tone: 'wait',
    body:
      '用微软账号登录，确认你拥有游戏，然后出发。前面的验证已经走通，最后一步还在等 Mojang 放行。',
    bullets: [
      '不借用别家的登录身份',
      '官方模式会确认游戏所有权，不绕过认证',
      '令牌只留在本机，放进系统凭据库',
    ],
  },
  {
    icon: 'wifi-off-20-regular',
    title: '离线模式',
    status: '已支持',
    tone: 'ok',
    body:
      '不调用 Mojang 的 API，只启动你本机已有的实例。适合单人、本地测试和离线环境。',
    bullets: [
      '不连接正版验证服务器',
      '不伪造正版会话',
      '窗口里的离线名字只留在本机',
    ],
  },
  {
    icon: 'globe-20-regular',
    title: '第三方认证',
    status: '接入中',
    tone: 'doing',
    body:
      '连接兼容的第三方认证服务器。认证文件由你自己提供，启动器不内置、不分发。',
    bullets: [
      '需要你提供认证文件和服务器地址',
      '只把参数交给游戏，不改写服务器',
      '不碰别人的账号，也不借用别人的身份',
    ],
  },
]

export const modeNote =
  '三条路互不替代：官方模式确认所有权，离线模式不碰官方服务，第三方模式走对应的认证服务器。'

export const status: StatusItem[] = [
  { label: '本地启动链', state: '已跑通', tone: 'ok', detail: 'Java、内存、参数、进程监听' },
  { label: '原版下载 / 安装', state: '已接上', tone: 'ok', detail: '官方版本列表、客户端、库与资源；校验后安装' },
  { label: 'Mod / 整合包来源', state: '接入中', tone: 'doing', detail: 'Modrinth 与 CurseForge 聚合；搜索和安装正在接' },
  { label: '模组 / 资源 / 日志', state: '已支持', tone: 'ok', detail: '启停、批量、元数据检查、日志尾部、崩溃报告' },
  { label: '导入导出 / 拖放 / 背景音乐', state: '已支持', tone: 'ok', detail: 'zip、mrpack、拖入模组、本地背景与音乐' },
  { label: '官方登录验证', state: '已验证', tone: 'ok', detail: '登录验证前面的步骤已经走通' },
  { label: '官方登录放行', state: '等 Mojang 放行', tone: 'wait', detail: 'Mojang 审核通过后即可登录' },
  { label: '启动器内正版登录入口', state: '已接', tone: 'wait', detail: '登录、令牌保管与启动参数已接，等放行' },
  { label: '签名自更新 / 皮肤', state: '未开始', tone: 'wait', detail: '钥匙已生成；皮肤预览与更新服务器待定' },
]

export const boundaries: Boundary[] = [
  {
    icon: 'cloud-off-20-regular',
    title: '不托管，也不镜像',
    body:
      'RL 没有下载服务器，也不保存游戏文件。原版只从 Mojang 官方源获取，Mod 只从 Modrinth / CurseForge 的官方源获取；她只负责选择、校验和安装。',
  },
  {
    icon: 'lock-closed-20-regular',
    title: '不收集遥测',
    body:
      '这个站点不设置统计脚本，也不做访问追踪。托管环境只写入必要的安全 Cookie（见隐私说明）。启动器的设置与日志留在本机；接入正版登录后，令牌放进系统凭据库，不上传。',
  },
  {
    icon: 'heart-20-regular',
    title: '不是官方，也不冒充',
    body:
      '与 Mojang、Microsoft、PCL 作者都没有隶属关系。不使用 PCL2 的代码或素材；Minecraft 等名称与商标归各自权利人。',
  },
]

export const faqs: Faq[] = [
  {
    q: 'RL 会帮我下载 Minecraft 吗？',
    a: '会，但只从 Mojang 官方源下载。RL 没有下载服务器，也不做镜像；文件校验完成后才会放进本地世界。',
  },
  {
    q: 'Mod 和整合包从哪里来？',
    a: '从 Modrinth 与 CurseForge 的官方 API / CDN 来，两个来源会聚合在同一个下载页里。CurseForge 需要官方 API key，RL 不会内置别人的 key。',
  },
  {
    q: '现在能用正版登录吗？',
    a: '启动器里的登录入口已经接上，前面的验证也走通了；最后一步还在等 Mojang 放行。审核通过前，界面会如实显示“等放行”。',
  },
  {
    q: '离线模式会被官方禁止吗？',
    a: '离线模式不调用 Mojang 的官方服务，只启动本地实例；官方模式会确认游戏所有权。审核由 Mojang 决定，我们不会用离线模式绕过正版服务器。',
  },
  {
    q: '我的账号令牌去哪了？',
    a: '这个站点不接触令牌。启动器把令牌放进系统凭据库；设置、日志和世界都留在本机。',
  },
  {
    q: '和 PCL2 是什么关系？',
    a: 'PCL2 是行为参照：页面结构、交互流程和启动链给过人家很多启发。RL 不是它的官方后续，也不包含它的代码、图片、字体或文案。',
  },
]

export const reviewer = {
  title: 'For Mojang AppID Review',
  paragraphs: [
    'RipplesLauncher is a local-first Minecraft: Java Edition launcher for Windows. It does not host or mirror game files, mods, Java runtimes, or account credentials.',
    'Vanilla files are downloaded directly from Mojang official servers and verified before installation. Mods and modpacks are fetched from the official Modrinth and CurseForge APIs/CDNs. RipplesLauncher does not operate a download server or a mirror.',
    'The official login flow uses Microsoft OAuth 2.0 device code flow and is being integrated. It is designed to verify game ownership through the official Minecraft Services entitlements endpoint and to fetch the player profile before launching. It does not bypass authentication, ownership, or license checks.',
    'Offline mode never calls Mojang services and is intended for local/offline use. Third-party authentication uses authlib-injector for compatible servers.',
    'The official login flow currently reaches XSTS successfully; the final Minecraft Services call is awaiting AppID allowlisting. This site is the project public information page; no game content is hosted here.',
    'Privacy: this site uses no analytics or cookies. Downloads connect directly to the official content source. See /privacy. Contact: github.com/Cyrene2008.',
  ],
}

export const privacy = {
  title: '隐私说明',
  updated: '更新于 2026 年 10 月 31 日',
  intro:
    '这份说明只描述 rl.cyrene.hk 这个公开介绍页，以及 RipplesLauncher 当前版本会接触到的数据。人家尽量把话说清楚，不藏小字。',
  sections: [
    {
      heading: '这个站点收集什么',
      body:
        '站点本身不设置统计脚本或广告，也不要求登录。托管方 Cloudflare 会为安全和性能处理必要的访问日志（例如 IP 地址、User-Agent、请求时间），并可能设置必要的安全 Cookie（例如 __cf_bm）；服务器一侧的安全防护也会写入一个只用于识别会话的 Cookie（server_name_session）。这些 Cookie 都由托管方按其政策处理，不用于追踪你。',
    },
    {
      heading: '启动器里的数据',
      body:
        '设置、世界列表和下载记录保存在本机配置目录，日志只读取本地文件，不会上传。接入正版登录后，令牌会放进操作系统凭据库；启动器不会把令牌发送到本站。',
    },
    {
      heading: '下载时会连接哪里',
      body:
        '原版文件直连 Mojang 官方服务器；Mod 与整合包直连 Modrinth / CurseForge 的官方 API 与 CDN。RL 不代理、不缓存、不做镜像。CurseForge API key（如果填写）只保存在本机，不发送给 RL。',
    },
    {
      heading: '第三方服务',
      body:
        '当你选择正版登录时，Microsoft、Xbox Live 与 Minecraft Services 会按各自的隐私政策处理登录与所有权校验。选择第三方认证时，对应认证服务器会处理你的账号信息；下载时，内容源会看到你的网络请求。',
    },
    {
      heading: '联系与变更',
      body:
        '如果对隐私有疑问，可以在 github.com/Cyrene2008 找到项目所有者。说明有变化时，人家会更新本页日期，不悄悄改旧内容。',
    },
  ],
}

export const terms = {
  title: '使用边界',
  updated: '更新于 2026 年 10 月 31 日',
  intro:
    'RipplesLauncher 是一个独立的本地优先项目。下面这些边界，是为了让它能安静地待在你的电脑里。',
  sections: [
    {
      heading: '独立项目',
      body:
        'RL 与 Mojang Studios、Microsoft、Xbox 以及 PCL2 作者没有隶属关系，也不代表它们。Minecraft、Mojang、Microsoft、Xbox 等名称与商标归各自权利人所有。',
    },
    {
      heading: '下载与来源',
      body:
        'RL 不托管、不镜像游戏内容；原版只从 Mojang 官方源、Mod 与整合包只从 Modrinth / CurseForge 的官方源获取。下载前请确认你拥有游戏，并遵守 Minecraft EULA 与内容源的 API 条款。RL 不提供盗版或破解内容。',
    },
    {
      heading: '正版登录与审核',
      body:
        '正版登录需要 Mojang 的 AppID 白名单。审核通过前，启动器会明确显示“等放行”，不会假装登录成功。离线模式不调用 Mojang API，也不用于绕过正版服务器。',
    },
    {
      heading: '无保修',
      body:
        '项目按现状提供，不承诺适合特定用途。整理模组、移动文件或启动游戏前，请先备份世界；人家会尽量温柔，但不能替你的硬盘作保证。',
    },
    {
      heading: '联系',
      body: '可以在 github.com/Cyrene2008 找到项目所有者。',
    },
  ],
}

export const footer = {
  tagline: '把故事留在本地，把明天交还给你。',
  note: '独立项目 · 不是 Mojang / Microsoft 官方产品',
  version: 'v26.0.0 · 2026',
}
