# PCL2 勘察笔记

> 只读勘察，未修改 PCL2 源文件。记录时间：2026-10-31。
>
> 目的：把 PCL2 的页面、交互、启动链、设置与安全边界整理成 RL 的实现依据；不把 PCL2 代码/素材带入本仓库。

---

## 1. 证据身份

| 对象 | 身份 |
|---|---|
| 源码参照 | `Meloong-Git/PCL`，commit `93ede5d9e638c99fcec853a9ba1eecd91ceee7f5`，提交信息 `2.99.0.1 正式版`（2026-10-25） |
| 付费快照 | `.plan/Plain Craft Launcher 2.exe`，.NET Framework 4.8，托管程序集版本 `2.13.1.1`，SHA-256 `109f1208504299a11a7aadc5ac78307467d8be1e73dd33bd00d4789afce6b1e1` |
| 快照开关 | `RestrictMcDownload = True`（开源分支同样关闭 MC 下载入口） |
| 许可 | 自定义《PCL 分发有限许可》，不是 OSI 开源许可；详见 `docs/legal-boundaries.md` |

快照 exe 与源码仓库版本不一致（2.13.1.1 vs 2.99.0.1）。行为以源码仓库为主；exe 只用于确认程序集身份与托管结构。REA 的 `inspect_managed_members` 因 64 MB 表示预算限制无法读取完整成员表，因此没有继续做反编译；后续以公开源码为行为参照。

---

## 2. 勘察方法

三路只读探索 + 本地定向核对：

1. **应用外壳与页面**：`FormMain`、`Pages/**`、`Controls/**`、登录页、实例详情、设置页、任务页、帮助/关于、联机页。
2. **启动与实例核心**：`ModLaunch`、`ModMinecraft`、`ModJava`、`ModWatcher`、`ModCrash`、`ModModpack`、`LocalResource*`、`Resource*`、`PCLCS/Minecraft`。
3. **服务与平台**：`Application`、`ModMain`、`ModSecret`、`ModNet`、`ModEvent`、`ModMusic`、`Settings.vb`、`SettingService`、构建/CI。

输出：本笔记 + `docs/feature-map.md` + `docs/architecture.md`。

---

## 3. 对产品影响最大的发现

### 3.1 开源分支已经关闭 MC 下载

- `RestrictMcDownload = True`：MC 原版下载/安装页从导航隐藏；整合包安装被拒绝；启动页“下载游戏”入口不再出现。
- 但启动时仍会尝试**下载缺失的 libraries/assets**（`DlClientFix`），所以“启动”仍可能触网。
- RL 的替代：启动前只做本地完整性检查；缺文件列出路径，不自动下载。详见 `launch.rs` 的 `missing` 列表。

### 3.2 联机页被强制隐藏

- `ForcedSettings` 把 `UiHiddenPageLink`、`UiHiddenSetupLink` 置为 True。
- 联机代码仍在（EasyTier 房间、邀请码、延迟/人数/端口），但入口不可达。
- RL 不实现联机房间/穿透服务。

### 3.3 没有本地化系统

- 全部 UI 字符串硬编码简体中文；语言下拉被注释；没有 resx/语言文件/fallback。
- RL 目前也是简体中文；未来可用 ICU MessageFormat 外置，但不是当前优先级。

### 3.4 更新/签名/主题解锁是桩

- 开源分支的 `ThemeCheckAll`/`ThemeUnlock`/`UpdateCheckByButton` 为空实现或返回 False。
- 更新清单、签名、公钥、增量补丁逻辑不在可见源码中；`patches/*.patch` 是 `PA30` 二进制补丁，未被构建脚本引用。
- **不能把开源快照当作更新协议的事实来源**。RL 必须自行设计签名清单、原子替换、回滚。
- 主题色板映射/隐藏主题判定被裁剪；开源分支实际只有通用蓝色主题可用。

### 3.5 页面容器与导航栈

- `FormMain` 用左右两个 `MyPageRight` 容器，页面实例长期缓存，不销毁。
- 单一 `PageStack`：进入副页面压栈；返回取栈顶；主页面切换清空栈；没有前进历史。
- 左栏二级切换不进入 `PageStack`。
- 标题栏主/副双态，带淡出/位移/OutBack 动画。
- `MyPageRight` 有 10 个状态（Empty/LoaderWait/LoaderEnter/LoaderStayForce/LoaderStay/LoaderExit/ContentEnter/ContentStay/ContentExit/PageExit）；加载环至少 400ms。
- RL 当前用 Vue Router；下一步需要补“单栈回退 + 主/副标题栏”语义，或在路由 meta 中模拟。

### 3.6 启动链

- 版本 JSON：支持 `inheritsFrom`、HMCL `patches`、子 libraries 先于父（Java ≤8 classpath first-wins）、旧版 `minecraftArguments`。
- 实例“已安装”只要求 JSON 可解析 + `mainClass` + 父 JSON 存在；不要求 jar/libraries/assets 完整。
- 隔离：`PathIndie` 决定游戏目录；有 mods/saves 强制隔离；全局默认隔离所有版本。
- Java：候选目录 + `-XshowSettings:properties -version`；要求 64 位；按 `|major-21|` 排序；兼容矩阵复杂（MC 版本/Forge/NeoForge/Fabric/OptiFine/LiteLoader）。
- 启动：预检查 → Java → 登录 → 文件补全 → 参数 → natives → 预运行 → 自定义命令 → 进程 → watcher → 结束。
- Classpath：主 jar + 非 native 库；OptiFine 移到倒数第二；库按 name 去重保留高版本。
- Natives：解压 `.dll` 到 `<version>/<name>-natives`；非 ASCII 路径回退；不校验 Zip Slip（RL 已用 `enclosed_name`）。
- 参数占位符：`classpath`、`classpath_separator`、`natives_directory`、`library_directory`、`pure_directory`、`launcher_name`、`launcher_version`、`version_name`、`game_directory`、`assets_root`、`game_assets`、`assets_index_name`、`auth_player_name`、`auth_uuid`、`auth_access_token`/`auth_session`、`user_type`、`primary_jar`、`user_properties`、`version_type`、`resolution_width/height`。
- Watcher：窗口类名（GLFW30/SDL_app/LWJGL/SunAwtFrame）、日志阶段、崩溃触发、退出码分类；RL 尚未实现。
- 取消：杀进程 + watcher；RL 尚未实现。

### 3.7 账号

| 模式 | 是否需要秘密 | RL 计划 |
|---|---|---|
| 离线 | 否 | ✅ 用户名 + 离线 UUID；皮肤待做 |
| 微软设备码 | 需要公开 client id（PCL 从环境变量取） | ⏳ 注册 client id；Token 存 OS 密钥库 |
| Nide | 需要 `nide8auth.jar`（运行时获取） | ⏳ 可选插件；不内置 agent jar |
| Authlib-Injector | 需要 `authlib-injector.jar` + 服务器元数据 | ⏳ 可选插件；不内置 agent jar |
| 密码保存 | PCL 用 DES + 固定 IV + 识别码派生 | ⛔ 不复刻；用 OS 凭据库或不保存 |

### 3.8 设置

- 192 个键；旧式 `Settings`（INI/注册表/实例）+ 新式类型化 `Configs`。
- 存储：`PCL/Setup.ini`（`Key:Value`，整文件重写，无原子替换）；实例 `PCL/Setup.ini`；注册表；加密项 DES。
- 即时保存；分页重置；没有全局恢复出厂；导入/导出是占位。
- 关键默认：`LaunchArgumentIndieV2=4`（隔离所有）、`LaunchRamType=0`（自动）、`LaunchAdvanceGC=4`（调优 G1）、`ToolDownloadThread=63`、`ToolDownloadSpeed=42`、`UiLauncherTransparent=600`、`UiLauncherTheme=0`。
- RL：当前只做子集；下一步 schema 驱动 + 原子配置 + 迁移日志；凭据用 OS 密钥库。

### 3.9 网络与安全

- HTTP：HttpClient + CacheCow；25s 默认；有限重试；429 sleep；多源并行；下载引擎 64 线程；进程内续传；源熔断；限速。
- 安全弱点（不复制）：
  - DES + 固定 IV，无 MAC；
  - 远程 XAML 在启动器进程内执行；
  - 自定义事件可执行命令/写注册表；
  - Natives 解压未 canonicalize；
  - 更新入口传路径，签名不可见；
  - TLS 可对登录主机关闭验证；
  - 遥测默认开启；
  - INI 整文件重写，崩溃可能损坏。
- RL：不做内容下载、不做远程代码、不做遥测；自更新签名；配置原子写；路径规范化。

### 3.10 主题 / 背景 / 音乐 / 自定义主页

- 15 个主题 + 隐藏解锁；HSL 生成 8 级主色 + 背景；开源分支映射被裁剪。
- 背景图：`PCL/Pictures` 递归、随机、13 种适配、透明度/模糊/彩色叠加。
- 标题栏：无/矢量 Logo/文本/图片；`UiLogoLeft` 只在无 Logo 时生效。
- 音乐：NAudio；`PCL/Musics` 递归；随机/顺序；随游戏启动/退出播放/暂停；音量 0–1000。
- 自定义主页：空白/本地 XAML/远程 XAML/25 个预设；26 种事件；远程缓存 10 分钟；XAML 注入不是沙箱。
- RL：不做远程 XAML；计划声明式 JSON 卡片 DSL + 能力白名单；主题/背景/音乐后续。

### 3.11 任务管理

- 左统计 + 右任务卡；300ms 刷新；子步骤状态；取消；失败复制；清空自动返回。
- RL 计划 Rust `Task` 事件流 + Pinia store；首批任务：扫描/导入/导出。

### 3.12 Mod / 资源

- PCL 只扫描 `mods` 顶层（Forge <1.13 另有子目录）；扩展名 `jar/zip/litemod`；`.disabled`/`.old` 为禁用；同名启用/禁用保留启用项。
- 启停 = 重命名；删除默认回收站，Shift 永久；批量 Ctrl+A；拖入 jar。
- **PCL 不读本地 jar 元数据**；显示名/描述/版本来自远程 hash（Modrinth SHA1 / CurseForge Murmur2）。
- RL 已补：读取 `fabric.mod.json`、`META-INF/mods.toml` 描述；启停安全重命名；下一步批量/依赖/冲突。

### 3.13 整合包 / 崩溃分析

- 整合包支持 CurseForge/Modrinth/MCBBS/MMC/HMCL/纯压缩包；overrides、路径穿越检查、重复文件、`.pclignore`；导出 zip/mrpack + 规则。
- 崩溃分析：收集 crash-reports/latest.log/debug.log/捕获输出；硬签名 → 堆栈关键词 → 中/低优先级；中文解释 + 建议；导出 zip 脱敏。
- RL：只做本地导入/导出，缺文件列清单不下载；崩溃规则本地化、可测试、不自动修复。

---

## 4. 关键文件索引

| 文件 | 用途 |
|---|---|
| `Plain Craft Launcher 2/FormMain.xaml(.vb)` | 外壳、导航栈、页面切换、热键、拖放、窗口生命周期 |
| `Plain Craft Launcher 2/Application.xaml(.vb)` | 启动、单实例、异常、DLL 解析、目录/权限 |
| `Controls/MyPageRight.vb` | 10 状态页面容器、加载/内容动画 |
| `Controls/MyListItem.xaml(.vb)` | 列表项选择/按钮/右键/动画 |
| `Controls/MyCard.vb` | 卡片折叠/懒加载/阴影 |
| `Pages/PageLaunch/PageLaunchLeft/Right.xaml(.vb)` | 首页、登录态、启动按钮、启动覆层、自定义主页 |
| `Pages/PageSelectLeft/Right.xaml(.vb)` | 文件夹/版本选择、F11、删除确认 |
| `Pages/PageInstance/**` | 概览/设置/修改/Mod/导出 |
| `Pages/PageSetup/Settings.vb` | 192 个设置、默认值、来源、加密、回调 |
| `Pages/PageSetup/SettingService.vb` | 设置绑定、即时保存、分页重置 |
| `Pages/PageDownload/**` | 下载/资源页（RL 排除） |
| `Pages/PageSpeedLeft/Right.xaml(.vb)` | 任务管理 |
| `Pages/PageOther/**` | 帮助/关于/百宝箱 |
| `Pages/PageLink/PageLinkMain.xaml(.vb)` | 联机（RL 排除） |
| `Modules/Minecraft/ModLaunch.vb` | 启动流水线 |
| `Modules/Minecraft/ModMinecraft.vb` | 实例/版本/隔离/库/资源 |
| `Modules/Minecraft/ModJava.vb` | Java 兼容矩阵、每实例 Java 模式 |
| `Modules/Minecraft/ModWatcher.vb` | 进程/窗口/日志阶段/崩溃/退出 |
| `Modules/Minecraft/ModCrash.vb` | 崩溃分析规则 |
| `Modules/Minecraft/ModModpack.vb` | 整合包格式与导入 |
| `Modules/Resource/LocalResource*.vb` | Mod 扫描、启停、缓存 |
| `Modules/ModMain.vb` | Toast/Modal/提示、参数替换、帮助 |
| `Modules/Base/ModNet.vb` | 网络/重试/下载引擎（RL 不实现内容下载） |
| `Modules/ModSecret.vb` | 裁剪/强制隐藏/更新桩 |
| `PCLCS/Minecraft/McVersion.cs` | 版本/加载器识别 |
| `PCLCS/Java.cs` | Java 搜索/验证/排序 |

---

## 5. 未决问题

1. PCL 许可证的“重度使用”是否适用于 RL？需要作者许可或法律审查。
2. 微软登录的公开 client id 从哪里注册、如何合规？
3. 自更新托管与签名密钥如何管理？
4. 整合包导入是否需要支持 CurseForge/Modrinth 的“缺文件提示”格式？
5. 崩溃规则库需要覆盖到哪些加载器/版本？
6. 是否要做多语言？当前只有简体中文。
7. 主题/背景/音乐是否纳入 26.x，还是留到 27.x？

---

## 6. 对 RL 的直接结论

- **保留行为**：页面结构、实例发现、版本继承、Java 发现、启动参数、日志、Mod 启停、任务模型、设置分类、崩溃分析思路。
- **重做信任边界**：配置原子写、OS 密钥库、签名自更新、路径安全、无远程 XAML/命令、无遥测。
- **不复制**：代码、素材、文案、主题名/配色、XAML 主页、命令事件、DES 加密、更新入口。
- **产品差异化**：昔涟的文案与视觉、本地优先、无内容分发、可审计的更新、清晰的安全边界。
