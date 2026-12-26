> [!NOTE]
> `cyrene.hk` 正在办理备案、解析暂时关闭，很快就回来～ 这段时间请先用新地址：<https://rl.昔涟.cn/>
>
> `cyrene.hk` is temporarily offline while its ICP filing is in progress — we'll be back soon. Please use <https://rl.昔涟.cn/> in the meantime.

# RipplesLauncher · 涟漪启动器

> 把故事留在本地，把明天交还给你。

RipplesLauncher（简称 **RL**）是一个**本地优先、去中心化**的 Minecraft 启动器。它只照顾你电脑里已经存在的世界：识别本地实例、整理模组与资源、准备 Java、读取日志，然后把启动的主动权交还给你。

它**不托管、不镜像**游戏本体、模组、材质、光影、数据包或整合包；需要下载时，只从 Mojang、Modrinth、CurseForge 等官方或授权源直接获取。它只更新它自己。

当前版本：**26.0.0**（版本号遵循 `年份.大版本.小版本`）。

标题栏与安装包图标使用项目所有者提供的本地「昔涟」表情包素材；角色与素材权利归原权利人所有，公开分发前请替换为原创或已授权图标。详见 [NOTICE](NOTICE.md)。

---

## 现在能做什么

- 用 WinUI 3 / Fluent Design 的桌面外壳浏览首页、世界、任务、心跳（日志）、习惯（设置）与关于页；浅粉主题、白色圆角卡片、左侧图标导航。
- 自动寻找本机 Java，并读取版本、厂商、架构。
- 下载页：原版游戏从 Mojang 官方源获取；Mod / 整合包会聚合 Modrinth 与 CurseForge（CurseForge 需要官方 API key）。
- 账号页：离线 / 微软 / 第三方三条路；微软设备码登录已能走到 XSTS，Minecraft 最后一步等 AppID 白名单；正版与 authlib 启动参数已接，刷新令牌存系统凭据库并会自动恢复会话。
- 每个世界可以单独挑 Java、内存、JVM/游戏参数；启动前会检查 Java 最低版本。
- 扫描 `%APPDATA%\.minecraft`、用户目录、当前目录或你指定的游戏目录；也可以登记多个游戏目录，一起扫描。
- 识别原版 / Forge / NeoForge / Fabric / Quilt / OptiFine / LiteLoader 实例。
- 读取实例里的模组、资源包、光影、数据包与存档清单，并能在本地把它们轻轻收起或放回；支持多选批量整理。
- 识别 Fabric / Quilt / Forge / NeoForge / LiteLoader 的本地模组元数据，提示重复 modId、缺失前置、前置被停用和声明不兼容。
- 把世界放进收藏、藏起来，或移入系统回收站。
- 读取 `logs/latest.log` 的尾部，跟着世界一起呼吸，并给出轻量的线索提示；也能读取最新崩溃报告。
- 为一个本地实例整理 classpath、natives、资源索引与启动参数，使用离线档案拉起游戏。
- 监听游戏进程的退出；启动中也可以把它轻轻停下。
- 顺着日志标记显示启动阶段（登录、图形、声音、世界打开），首页有一条小小的进度。
- 记住你的主题、点缀色、Java、内存、离线名字、收藏与隐藏世界等偏好，并写入本机配置文件。
- 手边的小动作：`Enter` 出发、`Esc` 回来/停下、`F5` 刷新世界或心跳。
- 把本地实例收成一个 zip；导入本地 `.zip` / `.mrpack`，只解开包里的 overrides，缺什么列清单，不替你下载。
- 拖入 `.jar` / `.litemod` 会放进当前世界的 mods；拖入 `.zip` / `.mrpack` 会带到世界页。
- 给世界起一个只属于涟漪的显示名；磁盘文件夹不会被改名。
- 用本地图片做背景（透明度/模糊可调），播放本地音乐（音量/自动播放/循环），状态栏可暂停。
- 任务页会留下扫描、批量整理和移入回收站的脚步。

> 目前是 **26.0.0 基础骨架**。PCL2 的完整页面矩阵、任务管理、整合包导入导出、崩溃分析、主题/背景/音乐、自更新与账号体系还在路线图里。功能地图、视觉设计与路线图保留在本地，不随仓库发布。

公开门面 `rl.cyrene.hk` 的文案与部署手册只在本机 `docs/site` 里，不随仓库发布。

---

## 技术栈

| 层 | 选择 |
|---|---|
| 界面 | Vue 3 + TypeScript + Vite |
| 路由 | Vue Router |
| 状态 | Pinia |
| 组件 | [vue-fluent-widgets](https://github.com/Cyrene2008/VueFluentWidgets)（Fluent / WinUI 3 风格） |
| 桌面 | Tauri 2 |
| 核心 | Rust |
| 包管理 | bun |

## 快速开始

```bash
bun install
bun run dev          # 浏览器预览（使用 mock 数据）
bun run tauri:dev    # 桌面端开发
bun run build        # 前端类型检查 + 生产构建
bun run tauri:build  # 打包桌面应用
bun run tauri:build -- --bundles nsis  # 只出 Windows NSIS 安装包
```

其他脚本：

```bash
bun run typecheck    # vue-tsc
bun run icons:build  # 从本地 Fluent 图标集生成按需子集
```

## 目录

```text
.
├─ src/                     Vue 前端
│  ├─ components/           外壳与通用组件
│  ├─ layouts/              主布局
│  ├─ views/                首页、世界、心跳、习惯、关于
│  ├─ stores/               Pinia：app / settings
│  ├─ lib/                  Tauri 桥接与浏览器 mock
│  ├─ router/               路由
│  ├─ styles/               全局样式与设计令牌
│  └─ assets/               按需生成的 Fluent 图标子集
├─ src-tauri/               Rust 核心
│  └─ src/
│     ├─ commands.rs        Tauri 命令
│     ├─ java.rs            Java 发现
│     ├─ instance.rs        实例 / 资源 / 日志扫描
│     ├─ launch.rs          本地启动链
│     └─ model.rs           共享数据类型
├─ docs/                    本地文档（不随仓库发布）
├─ scripts/                 图标子集生成
└─ .plan/                   本地只读参照（已 gitignore，不发布）
```

## 边界

- 不内置、不镜像、不分发任何 Minecraft 游戏内容或社区资源；下载只从官方/授权源直接获取并校验。
- 不远程执行 XAML / 脚本；不提供任意命令执行入口。
- 不使用 PCL2 的源代码、素材或品牌；只把它的页面与交互作为行为参照，重新实现。
- 与 Mojang、Microsoft、PCL 作者均无隶属关系。

PCL2 的许可证是自定义的《PCL 分发有限许可》，不是 OSI 开源许可。RL 没有使用 PCL 的源代码或素材，因此该许可证通常不会自动延伸到 RL 的原创代码；但仓库指南中关于“大量重新实现实质功能”的署名/命名说明、以及商标与不正当竞争等边界，仍建议在发布前请律师做一次审查。法律与边界笔记保留在本地，不随仓库发布。

## 版本号

`年份.大版本.小版本`，例如 `26.0.0`。每过一年，重新数一次涟漪。

## 许可

本仓库的许可协议尚未确定（TBD）。在确定之前，请不要默认它可以按某个开源许可证再分发。第三方依赖与行为参照的说明见 [NOTICE](NOTICE.md)。
