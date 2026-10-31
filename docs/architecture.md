# 架构

> 版本：26.0.0 · 基础骨架
>
> 目标：本地优先、去中心化、可审计。远程能力只保留“启动器自更新”这一条，并且必须签名、可验证、可回滚。

---

## 1. 总览

```text
┌────────────────────────────────────────────────────────────┐
│ Vue 3 + TypeScript + Vue Router + Pinia                    │
│                                                            │
│  App.vue ── FluentTheme                                    │
│  MainLayout ── AppTitleBar + FluentNavigationView          │
│  Views: Home / Worlds / Tasks / Detail / Logs / Settings / About
│  Stores: app / settings / tasks
│  Bridge: invoke + browser mock                             │
└───────────────────────────┬────────────────────────────────┘
                            │ Tauri IPC
┌───────────────────────────▼────────────────────────────────┐
│ Rust / Tauri 2                                             │
│                                                            │
│  commands.rs ── 受控命令面 + 启动进程登记表                  │
│  config.rs   ── 设置读写、原子替换、损坏回退                 │
│  java.rs     ── Java 发现与探测                             │
│  instance.rs ── 实例/资源/日志扫描、安全重命名、回收站       │
│  launch.rs   ── 版本继承、规则、参数、natives、进程          │
│  model.rs    ── camelCase DTO                               │
└───────────────────────────┬────────────────────────────────┘
                            │ 本地文件系统 / 子进程
┌───────────────────────────▼────────────────────────────────┐
│ 用户自己的 .minecraft / 实例目录 / Java / 日志              │
│ （RL 不托管、不镜像、不分发这些内容）                        │
└────────────────────────────────────────────────────────────┘
```

---

## 2. 前端

### 2.1 入口与外壳

| 文件 | 职责 |
|---|---|
| `src/main.ts` | 创建 Vue、Pinia、Router；注册按需生成的 Fluent 图标子集；引入组件库样式 |
| `src/App.vue` | `FluentTheme`（主题/材质/点缀色）；挂载后初始化 app store |
| `src/layouts/MainLayout.vue` | 标题栏、侧栏导航、路由内容、状态栏 |
| `src/components/AppTitleBar.vue` | 无边框窗口拖动区、窗口控制（Tauri window API） |
| `src/router/index.ts` | hash 路由：首页/世界/详情/心跳/习惯/关于 |
| `src/styles/main.css` | 设计令牌、页面骨架、通用卡片/网格/过渡 |

视觉方向是 **WinUI 3 / Fluent**：浅粉背景、白色圆角卡片、左侧图标导航、40px 标题栏、右下启动台；PCL2 只参考交互与功能，不复制视觉。详见 `docs/design.md`。

### 2.2 页面

| 路由 | 页面 | 作用 |
|---|---|---|
| `/` | `HomeView` | 品牌 Hero、当前世界、启动、离线档案、边界提示 |
| `/instances` | `InstancesView` | 游戏目录、扫描、搜索、实例卡 |
| `/instances/:id` | `InstanceDetailView` | 概览、模组/资源包/光影/存档、启用/停用 |
| `/logs` | `LogsView` | 选择实例、读取 `latest.log` 尾部、自动刷新、复制 |
| `/settings` | `SettingsView` | 主题、点缀色、材质、Java、目录、内存、离线名、更新/托盘/进阶 |
| `/about` | `AboutView` | 版本规则、原则、技术栈、参照与边界 |

### 2.3 状态

| Store | 状态 | 行为 |
|---|---|---|
| `useSettingsStore` | theme / accent / material / language / gameDirectory / javaPath / memoryMb / window / closeToTray / updateChannel / offlineUsername / favoriteInstances / hiddenInstances | `hydrate()`：优先读 Rust `settings.json`，浏览器回退 localStorage；深度 watch + 260ms 防抖写入；`reset()` |
| `useAppStore` | appInfo / javaList / instances / activeInstanceId / loading / error / launchState / lastLaunchPid / lastExit | `initialize`、`refreshInstances`（主目录 + 附加目录合并）、`detectJava`、`setActiveInstance`、`launchActive`（先读实例覆盖）、`cancelLaunch`；监听 `launch-exit` |
| `useTasksStore` | tasks / activeCount / recent / hasFinished | `create`、`setStep`、`setProgress`、`complete`、`fail`、`clearFinished` |

设计约束：

- **浏览器预览必须可用**：`bridge` 在非 Tauri 环境返回 mock 数据，便于 UI 开发。
- **不把技术错误直接抛给用户**：桌面命令失败时，文案仍是昔涟的口吻；技术细节留给日志/未来的诊断页。
- **设置即时保存**：`watch(deep)` + 防抖；Tauri 下写 Rust 配置，浏览器下写 localStorage。

### 2.4 Tauri 桥接

`src/lib/bridge.ts`：

```ts
isTauri()            // 检测 __TAURI_INTERNALS__
call<T>(cmd, args, fallback)
loadSettings()       // load_settings
saveSettings(s)      // save_settings
getAppInfo()         // get_app_info
detectJava()         // detect_java
scanInstances(root)  // scan_instances
scanInstanceResources(gameDir, kind)
setResourceEnabled(path, enabled)
deleteResources(paths)
deleteInstance(gameDir, instanceId)
readLogTail(gameDir, maxLines)
revealPath(path)
openUrl(url)
launchInstance(gameDir, instanceId, options)
cancelLaunch(pid)
```

所有命令参数使用 camelCase；Rust 侧用 `#[tauri::command(rename_all = "camelCase")]` 与 `#[serde(rename_all = "camelCase")]` 对齐。

---

## 3. Rust 核心

### 3.1 命令面

| 命令 | 作用 | 风险边界 |
|---|---|---|
| `load_settings` / `save_settings` | 读写 `settings.json`；原子替换、备份、损坏回退 | 只写配置目录；不含密码/Token |
| `load_instance_settings` / `save_instance_settings` | 按 `gameDir::id` 读写每个世界的 Java/内存/JVM/游戏参数 | 只写 `instances.json` |
| `get_app_info` | 返回名称/版本/平台/架构 | 只读 |
| `detect_java` | 扫描 JAVA_HOME、PATH、常见 JDK 目录；执行 `java -XshowSettings:properties -version` | 只读；不执行目标代码 |
| `scan_instances` | 发现游戏目录、解析版本 JSON、统计本地内容 | 只读 |
| `scan_instance_resources` | 扫描 `mods`/`resourcepacks`/`shaderpacks`/`datapacks`/`saves` | 只读 |
| `analyze_mods` | 读取本地模组元数据，检查重复 modId、缺失/停用前置、`breaks` 冲突 | 只读 |
| `export_instance` | 把本地实例的版本 JSON/JAR、mods、config、资源包、光影、数据包、options、servers 写成一个 zip | 只读实例 + 写 `exports/`；不含存档 |
| `import_modpack` | 解开本地 zip/mrpack 的 overrides，写缺文件报告 | 只写 `versions/<name>`；路径清洗、配额、失败清理 |
| `install_mod` | 把拖入的 `.jar`/`.litemod` 放进当前实例的 `mods` | 只复制文件；同名冲突拒绝 |
| `set_resource_enabled` | `.jar` ↔ `.jar.disabled` 安全重命名；路径必须在选中 gameDir 内 | 只改目标文件；同名冲突拒绝；存档拒绝 |
| `delete_resources` | 把选中的本地资源移入系统回收站 | 只允许选中 gameDir 下的 `mods`/`resourcepacks`/`shaderpacks`/`datapacks` |
| `delete_instance` | 把版本文件夹移入系统回收站 | 只允许 `versions/<id>`，canonicalize 后校验父目录 |
| `read_log_tail` | 读取 `logs/latest.log` 或最新 `.log` 的最后 512 KB | 只读 |
| `read_latest_crash_report` | 读取最新 `crash-reports/*.txt`，没有则回退 `logs/latest.log` | 只读 |
| `reveal_path` | 在文件管理器中打开路径 | 路径必须存在 |
| `open_url` | 打开 http/https 链接 | 拒绝其他 scheme |
| `launch_instance` | 组装并启动本地 Java 进程；登记 PID，后台等待退出并发出 `launch-exit` 事件 | 只读本地文件 + 启动进程；不下载 |
| `cancel_launch` | 给已登记的进程发出停止信号 | 只作用于本启动器拉起且仍在登记表中的 PID |

### 3.2 Java 发现

1. 候选：`JAVA_HOME`、`JDK_HOME`、`PATH`、常见 JDK 根目录（Program Files / Adoptium / Microsoft / Zulu / BellSoft / Corretto / Semeru / RedHat / Azul / JetBrains / `.jdks` / `.sdkman`）。
2. 递归扫描深度 4，找 `bin/java.exe`（或 `bin/java`）。
3. 去重后执行 `-XshowSettings:properties -version`（Windows 下 `CREATE_NO_WINDOW`）。
4. 解析 `java.version`、`java.vendor`、`os.arch`；从版本号推导 major（支持 `1.8.0_xxx`）。
5. 过滤 major < 5 或 > 120；判断 64 位；按 major 降序排序。
6. 兼容性：实例 JSON 的 `javaVersion.majorVersion` 优先；否则从版本号推断（1.20.5+ → 21，1.18+ → 17，1.17 → 16，其余 8）。Forge/NeoForge/OptiFine 的特殊范围尚未加入。

已知限制：还没有做完整 Java 兼容矩阵（Forge/NeoForge/OptiFine/LiteLoader 特殊范围），也没有自动下载 JDK。

### 3.3 实例扫描

1. 目录来源：传入目录、`%APPDATA%\.minecraft`、用户目录 `.minecraft`、当前目录 `.minecraft`/`instances`、Prism/MultiMC 的 `instances` 父目录。
2. 目录候选：自身含 `versions`、含 `.minecraft/versions`、含 `minecraft/versions`，或子目录满足其一。
3. 每个 `versions/<folder>` 找 `<folder>.json`，否则找含 `mainClass` 的第一个 `.json`。
4. 读取 `id`、`inheritsFrom`、`libraries`，识别加载器：NeoForge → Quilt → Fabric → Forge → OptiFine → LiteLoader → 原版。
5. 统计 `mods`（仅启用 `.jar`）、`resourcepacks`、`shaderpacks`、`saves`；判断 `assets/indexes` 是否存在。
6. 最近修改时间取版本 JSON 的 mtime；按时间倒序。

### 3.4 资源扫描与启用/停用

- 扫描顶层目录（不做递归），跳过隐藏文件。
- 模组：`.jar`、`.jar.disabled`、`.jar.old`；显示名去掉后缀与扩展名。
- 资源包/光影/数据包：`.zip` 或目录，支持 `.disabled`/`.old`。
- 存档：只列目录，不提供启停。
- 描述：资源包读 `pack.mcmeta`；Fabric 模组读 `fabric.mod.json`；Forge 模组 `META-INF/mods.toml`，并兼容 `mcmod.info`、Quilt、LiteLoader。
- 元数据：modId、版本、加载器、前置、`breaks`、游戏版本范围；只读 zip 中央目录，不执行模组代码。
- 依赖检查：`analyze_mods` 汇总重复 modId、缺失前置、前置被停用、声明冲突；不联网。
- 启停：在已知目录内重命名；目标已存在则拒绝；不会删除文件。
- 批量：前端逐件调用 `set_resource_enabled`，进度写入任务；失败时保留错误信息。
- 删除：多选后两步确认，`trash` crate 移入系统回收站；只允许已知资源目录。

### 3.5 启动链

`launch_instance(game_dir, instance_id, options)`：

1. **校验**：实例名不含 `..`/斜杠；游戏目录与版本目录存在；Java 可执行文件存在；`mainClass` 非空。
2. **版本继承**：读取 `<id>.json`；递归 `inheritsFrom`（深度 ≤ 16）；子版本覆盖 `mainClass`、`assets`、`jar`、`type`；libraries 以 name 去重（子覆盖父）；`arguments.jvm/game` 父 + 子拼接。
3. **规则过滤**：`rules` 的 `os.name`、`os.arch`、`features`；未知 feature 视为 false；`os.version` 暂不匹配（已知限制）。
4. **Natives**：按 `natives` 分类器找 native jar；解压到 `versions/<id>/natives-rl`；跳过 `META-INF/`、`extract.exclude`、目录；使用 `enclosed_name` 防 Zip Slip。
5. **Classpath**：版本核心 jar + 规则允许的 library artifact；缺失文件汇总后拒绝启动（避免启动到一半才崩）。
6. **资源索引**：`assetIndex.id` 或 `assets` 或 `legacy`；索引缺失只警告，不阻止（有些实例仍能启动）。
7. **参数**：JVM 模板 + 游戏模板；替换 `${classpath}`、`${natives_directory}`、`${game_directory}`、`${assets_root}`、`${assets_index_name}`、`${auth_player_name}`、`${auth_uuid}`、`${auth_access_token}`、`${user_type}`、`${version_type}`、`${resolution_width/height}` 等；补 `-Xmx/-Xms`、`-Dlog4j2.formatMsgNoLookups=true`、launcher brand/version；补缺失的 `--username/--gameDir/...`；追加实例 JVM/游戏参数。
8. **兼容检查**：实例 JSON `javaVersion.majorVersion` 或推断值高于当前 Java major 时拒绝启动，并给出换 Java 的提示；前端也会先提示一次。
9. **离线 UUID**：`MD5("OfflinePlayer:<name>")`，设置 version/variant 位，格式化为 UUID。
10. **启动**：`java` + JVM 参数 + mainClass + 游戏参数；工作目录为游戏目录；stdout/stderr 写入 `logs/ripples-<timestamp>.log`；Windows 隐藏控制台；返回 PID/命令/日志路径/警告。
11. **Watcher**：后台线程用 `try_wait` 轮询；退出时发出 `launch-exit`（PID、退出码、是否取消、日志路径）；同时尾随日志，按 `Setting user:`、`lwjgl`、`OpenAL`、纹理创建等标记发出 `launch-stage`；`cancel_launch` 通过登记表设置停止标记并 kill 子进程。

已知限制：

- Watcher 只监听进程退出，还没有窗口检测、日志阶段、崩溃分类。
- Java 兼容只做了基础最低版本，Forge/NeoForge/OptiFine/LiteLoader 特殊范围待补。
- 没有资源对象完整性校验（只检查索引文件）。
- 微软登录已接到启动参数；Mojang AppID 白名单未批；完整 Yggdrasil 登录与本地皮肤待补。
- 旧版 `minecraftArguments` 只做空白切分，未处理引号。
- `os.version` 规则未实现，少数库可能选错。
- 自定义命令/启动前命令不提供。

### 3.6 崩溃报告

- `read_latest_crash_report(game_dir)`：优先最新的 `crash-reports/*.txt`/`.log`；没有崩溃报告时回退 `logs/latest.log`。
- 只读最后 512 KB / 最多 800 行；前端用 `src/lib/log-analysis.ts` 的本地规则给出线索。
- 不解析/执行报告里的代码，不自动删除或修改文件。

### 3.7 本地整合包

- **导出**：`export_instance` 写 zip；`export_mrpack` 写 `modrinth.index.json` + `overrides/`。zip 含版本 JSON/JAR、`mods`、`config`、`resourcepacks`、`shaderpacks`、`datapacks`、`options.txt`、`servers.dat`；mrpack 不塞游戏本体。
- **导入**：`import_modpack` 读取本地 `.zip`/`.mrpack`，识别 `overrides/`、`client-overrides/`、`minecraft/`、`.minecraft/` 或根目录；只解开本地文件，缺文件写入 `ripples-import-report.txt`。
- **安全**：`enclosed_name`、包名清洗、5 万文件 / 2 GB 配额、失败清理目标目录；不执行包内代码。
- **不下载**：Modrinth/CurseForge 声明的文件只用于“缺文件清单”，不会联网补全。
- 旧版 `minecraftArguments` 只做空白切分，未处理引号。
- `os.version` 规则未实现，少数库可能选错。
- 自定义命令/启动前命令不提供。

### 3.8 账号

- `auth.rs`：Microsoft 设备码 → Xbox Live → XSTS → `login_with_xbox` → `entitlements/mcstore` 所有权校验 → `minecraft/profile`。
- 刷新令牌写入 OS 凭据库（Windows Credential Manager / macOS Keychain / Linux Secret Service）；`account.json` 只保存名字、UUID、皮肤和 XUID，不保存令牌。
- 启动时自动用刷新令牌恢复会话；启动器启动前若会话过期，会先恢复再拉起游戏。
- `launch_instance` 在微软模式下填入 `--uuid`、`--accessToken`、`--userType msa`、`--xuid`；authlib 模式追加 `-javaagent:<jar>=<server>`。

### 3.9 下载

- `download.rs`：官方版本清单 → 版本 JSON → client.jar、libraries、asset index、assets；全部走 Mojang 官方 HTTPS 源。
- 文件先写 `.part`，SHA-1 与大小校验通过后再 rename；已存在且校验通过的文件直接复用。
- 并发：6 个文件同时下载；单文件 Range 分片待补。
- 事件：`download-progress`、`download-done`、`download-error`；任务可在下载页看到，也可取消。
- 来源白名单：`launchermeta.mojang.com`、`piston-meta.mojang.com`、`piston-data.mojang.com`、`resources.download.minecraft.net`、`libraries.minecraft.net`；不使用 BMCLAPI 或其他镜像。
- Mod / 资源包 / 光影 / 数据包：下一步接 Modrinth 与 CurseForge；CurseForge 使用用户提供的 API key，不内置。

---

## 4. 安全与信任边界

### 4.1 已做

- Tauri CSP：默认只允许 `self`、本地 asset、IPC、开发期 localhost；`style-src 'unsafe-inline'` 是组件库需要。
- 背景/音乐通过 Tauri asset protocol 读取本地文件；当前 scope 为 `**`，属于较宽的本地读取范围，发布前应收紧到用户选择的目录/文件。
- 远程能力最小化：没有内容下载、没有遥测、没有远程 XAML、没有任意命令执行。
- 路径：启动与扫描使用 `Path`；natives 使用 `enclosed_name`；资源启停只允许已知子目录。
- 链接：`open_url` 只允许 http/https；`reveal_path` 要求路径存在。
- 隐私：设置只存本机；日志只读本地；没有账号上传。
- 账号：刷新令牌存 OS 凭据库；`account.json` 只含名字/UUID/皮肤/XUID，不含令牌；启动时自动恢复。

### 4.2 待补

- 配置文件原子写 + 备份 + 迁移日志。
- 多账号、凭据轮换与迁移；当前只保存一个微软刷新令牌。
- 自更新签名清单（Ed25519）、SHA-256、原子替换、健康检查、回滚。
- 统一 canonicalize / 配额 / 符号链接拒绝（整合包导入、natives、资源扫描）。
- 日志字段白名单与脱敏（未来导出/诊断）。
- 可访问性：焦点环、`prefers-reduced-motion`、200% 缩放、键盘导航。

---

## 5. 持久化

当前：

- 设置：`%APPDATA%/RipplesLauncher/settings.json`（Rust 读写；原子替换 + 备份；损坏自动回退）。
- 实例设置：`%APPDATA%/RipplesLauncher/instances.json`（按 `gameDir::id` 保存 Java/内存/JVM/游戏参数）。
- 实例显示名/收藏/隐藏：`settings.json` 的 `favoriteInstances` / `hiddenInstances` / `instanceAliases`；只影响涟漪里的称呼，不改磁盘文件夹。
- 账号档案：`%APPDATA%/RipplesLauncher/account.json`（名字/UUID/皮肤/XUID，不含令牌）。
- 浏览器预览：回退到 WebView `localStorage`，key `ripples.settings.v2`。
- 游戏内容：用户自己的目录，RL 只读/重命名/移入回收站。
- 日志：用户自己的 `logs`。
- 任务：Pinia 内存状态，应用关闭后清空（未来可持久化）。

计划：

```text
%APPDATA%/RipplesLauncher/
  settings.json        # 非机密设置（已落地）
  instances.json       # 每实例覆盖（已落地）
  account.json         # 账号档案（不含令牌）
  cache/               # 可重建缓存
  logs/                # 启动器日志（轮换）
```

- 刷新令牌 → OS 凭据库（已落地）；账号档案 → `account.json`（不含令牌）。
- 写入：临时文件 + 备份 + rename；迁移先写日志，成功后提交。
- 导入/导出：导出时脱敏，不包含 Token/密码/绝对用户路径。

---

## 6. 构建与验证

```bash
bun install
bun run icons:build   # 生成按需 Fluent 图标子集
bun run typecheck
bun run build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
bun run tauri:build
```

当前验证结果（26.0.0）：

- `bun run typecheck`：通过。
- `bun run build`：通过；主包约 244 KB（图标子集优化后）。
- `cargo check`：通过。
- `cargo test`：3 个测试通过（Fabric / Forge 元数据、本地整合包 overrides 导入）。
- 未执行：`tauri:build`（打包耗时较长，留到发布前）。

---

## 7. 扩展点

| 扩展 | 设计 |
|---|---|
| 内容源 | **不内置**。如果未来由用户自行安装插件，必须显式启用、来源可见、默认关闭；核心不提供下载 UI。 |
| 本地导入器 | 整合包/实例导入器只读本地文件，返回“缺文件清单”，不自动联网。 |
| 崩溃规则 | 本地 JSON/TOML 规则表，可测试、可扩展；不执行规则中的代码。 |
| 主页 | 声明式 JSON 卡片 DSL + 能力白名单；禁止 XAML/JS。 |
| 主题 | CSS 变量/OKLCH 设计令牌；支持高对比度、减少动画。 |
| 自更新 | 独立 helper；只接受签名清单中的固定路径/哈希；A/B 目录 + 回滚。 |
