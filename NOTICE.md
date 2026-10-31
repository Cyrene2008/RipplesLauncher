# NOTICE

RipplesLauncher（涟漪启动器）是一个独立实现，不是 Plain Craft Launcher 2（PCL/PCL2）的官方后续，也不隶属于 PCL 作者、Mojang Studios 或 Microsoft。

## 行为参照

- **Plain Craft Launcher 2** — <https://github.com/Meloong-Git/PCL>
  - 本项目在需求调研阶段阅读其公开仓库，用于理解页面结构、交互流程、设置项与启动链行为。
  - 本仓库**不包含** PCL2 的源代码、二进制、图片、字体、文案或其他素材。
  - PCL2 使用自定义的《PCL 分发有限许可》，不是 OSI 开源许可。RL 没有使用其代码/素材，该许可证通常不会自动延伸到 RL 的原创实现；但指南中“大量重新实现实质功能”的署名/命名说明、以及商标与不正当竞争边界，仍建议在发布前做一次法律审查。详见 `docs/legal-boundaries.md`。
- **vue-fluent-widgets** — <https://github.com/Cyrene2008/VueFluentWidgets>
  - MIT License。通过 npm 以 `vue-fluent-widgets` 包引入。
- **Vue 3 / Vue Router / Pinia** — MIT License。
- **Tauri 2** — MIT 或 Apache-2.0 License。
- **Vite / TypeScript / Rust crates** — 各自许可证，详见依赖清单与 `Cargo.lock` / `bun.lock`。

## 内容边界

RipplesLauncher **不托管、不镜像**以下内容；需要时只从官方或授权源直接获取：

- Minecraft 游戏本体与版本文件（Mojang 官方 manifest/client/libraries/assets）；
- 模组、整合包、数据包、资源包、光影包（Modrinth、CurseForge 等官方 API/CDN）；
- Java 运行时（如接入，只从 Adoptium 等官方源）；
- 任何第三方账号凭据或内容源 API 密钥。

启动器读取用户本机上已经存在的文件；下载时由用户的网络直接连接官方源，RL 不运营下载服务器、不做镜像。启动器自身更新采用签名清单、原子替换与可回滚设计。

## 图标

- 启动器图标与标题栏头像使用项目所有者提供的本地「昔涟」表情包素材。
- 角色「昔涟」及《崩坏：星穹铁道》相关权利归 miHoYo / HoYoverse 所有；表情包原画权利归原作者所有。
- 本项目与 miHoYo / HoYoverse 无隶属关系，也不暗示官方背书。
- 该素材用于项目所有者的个人构建；公开分发前请替换为原创或已获授权的图标。

## 商标

Minecraft、Mojang、Microsoft、Xbox 等名称与商标归其各自权利人所有。本项目不使用它们暗示官方背书。

## 隐私

当前版本不包含遥测、账号上传或内容源请求。设置保存在本机（当前为 WebView `localStorage`，后续迁移到本地配置文件与系统凭据库）。日志只读取本地文件。
