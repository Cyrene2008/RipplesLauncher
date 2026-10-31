# NOTICE

RipplesLauncher（涟漪启动器）是一个独立实现，不是 Plain Craft Launcher 2（PCL/PCL2）的官方后续，也不隶属于 PCL 作者、Mojang Studios 或 Microsoft。

## 行为参照

- **Plain Craft Launcher 2** — <https://github.com/Meloong-Git/PCL>
  - 本项目在需求调研阶段阅读其公开仓库，用于理解页面结构、交互流程、设置项与启动链行为。
  - 本仓库**不包含** PCL2 的源代码、二进制、图片、字体、文案或其他素材。
  - PCL2 使用自定义的《PCL 分发有限许可》，不是 OSI 开源许可。该许可对“大量参考并重新实现其实质功能”设有署名、命名、公开源码等条件；发布前请阅读 `docs/legal-boundaries.md` 并自行完成合规审查。
- **vue-fluent-widgets** — <https://github.com/Cyrene2008/VueFluentWidgets>
  - MIT License。通过 npm 以 `vue-fluent-widgets` 包引入。
- **Vue 3 / Vue Router / Pinia** — MIT License。
- **Tauri 2** — MIT 或 Apache-2.0 License。
- **Vite / TypeScript / Rust crates** — 各自许可证，详见依赖清单与 `Cargo.lock` / `bun.lock`。

## 内容边界

RipplesLauncher 不提供以下内容的下载、镜像、托管或分发：

- Minecraft 游戏本体、版本文件、资源索引与官方资源对象；
- 模组、整合包、数据包、资源包、光影包；
- Java 运行时；
- 任何第三方账号凭据或内容源 API 密钥。

启动器只读取用户本机上已经存在的文件，并在用户明确操作时启动本地实例。启动器自身更新是唯一计划中的远程分发能力，且将采用签名清单、原子替换与可回滚设计。

## 商标

Minecraft、Mojang、Microsoft、Xbox 等名称与商标归其各自权利人所有。本项目不使用它们暗示官方背书。

## 隐私

当前版本不包含遥测、账号上传或内容源请求。设置保存在本机（当前为 WebView `localStorage`，后续迁移到本地配置文件与系统凭据库）。日志只读取本地文件。
