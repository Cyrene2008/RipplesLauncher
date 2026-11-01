import { invoke } from '@tauri-apps/api/core'
import type {
  AccountState,
  AppInfo,
  CrashReport,
  CurseForgeSearch,
  DeviceCode,
  DownloadTaskInfo,
  ExportResult,
  ImportResult,
  IsolationResult,
  InstanceSettings,
  InstanceSummary,
  JavaInfo,
  LogTail,
  LaunchResult,
  LoaderVersionInfo,
  LoginPoll,
  MemoryStatus,
  ModIssue,
  ModrinthSearch,
  ModrinthTranslation,
  ModrinthVersionInfo,
  ResourceEntry,
  VersionCatalog,
} from '@/types'
import type { SettingsState } from '@/stores/settings'
import { mockAppInfo, mockInstances, mockJavaList, mockResources } from './mock'

export const isTauri = (): boolean =>
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

export async function call<T>(
  command: string,
  args?: Record<string, unknown>,
  fallback?: () => T | Promise<T>,
): Promise<T> {
  if (isTauri()) {
    return invoke<T>(command, args)
  }
  if (fallback) {
    return fallback()
  }
  throw new Error(`这条小路只在桌面端通着呢……伙伴先去桌面版试试，好吗？`)
}

const wait = (ms = 180) => new Promise((resolve) => window.setTimeout(resolve, ms))

export const bridge = {
  loadSettings(): Promise<SettingsState | null> {
    return call('load_settings')
  },

  saveSettings(settings: SettingsState): Promise<void> {
    return call('save_settings', { settings })
  },

  getAppInfo(): Promise<AppInfo> {
    return call('get_app_info', undefined, () => mockAppInfo)
  },

  detectJava(): Promise<JavaInfo[]> {
    return call('detect_java', undefined, async () => {
      await wait()
      return mockJavaList
    })
  },

  prepareMemory(): Promise<MemoryStatus> {
    return call('prepare_memory', undefined, async () => {
      await wait(160)
      return { totalMb: 16384, availableMb: 8192, recommendedMb: 6656 }
    })
  },

  scanInstances(root?: string): Promise<InstanceSummary[]> {
    return call('scan_instances', { root: root || null }, async () => {
      await wait(240)
      return mockInstances
    })
  },

  scanInstanceResources(
    gameDir: string,
    kind: ResourceEntry['kind'],
  ): Promise<ResourceEntry[]> {
    return call(
      'scan_instance_resources',
      { gameDir, kind },
      async () => {
        await wait(160)
        return mockResources.filter((item) => item.kind === kind)
      },
    )
  },

  analyzeMods(gameDir: string): Promise<ModIssue[]> {
    return call('analyze_mods', { gameDir }, () => [])
  },

  installMod(gameDir: string, sourcePath: string): Promise<string> {
    return call(
      'install_mod',
      { gameDir, sourcePath },
      () => `（浏览器预览没有真的复制）${sourcePath}`,
    )
  },

  fetchVanillaCatalog(): Promise<VersionCatalog> {
    return call('fetch_vanilla_catalog', undefined, async () => {
      await wait(300)
      return {
        latestRelease: '1.21.4',
        latestSnapshot: '25w02a',
        versions: [
          {
            id: '1.21.4',
            kind: 'release',
            url: '',
            time: '2024-12-03T10:12:57+00:00',
            releaseTime: '2024-12-03T10:12:57+00:00',
          },
          {
            id: '1.21.3',
            kind: 'release',
            url: '',
            time: '2024-10-23T10:12:57+00:00',
            releaseTime: '2024-10-23T10:12:57+00:00',
          },
          {
            id: '25w02a',
            kind: 'snapshot',
            url: '',
            time: '2025-01-08T10:12:57+00:00',
            releaseTime: '2025-01-08T10:12:57+00:00',
          },
        ],
      }
    })
  },

  startVanillaInstall(
    gameDir: string,
    versionId: string,
    threads = 8,
  ): Promise<DownloadTaskInfo> {
    return call(
      'start_vanilla_install',
      { gameDir, versionId, threads },
      async () => {
        await wait(200)
        return { taskId: `preview-${versionId}`, versionId }
      },
    )
  },

  startLoaderInstall(
    gameDir: string,
    gameVersion: string,
    kind: string,
    javaPath = '',
    threads = 8,
    loaderVersion = '',
  ): Promise<DownloadTaskInfo> {
    return call(
      'start_loader_install',
      { gameDir, gameVersion, kind, javaPath, threads, loaderVersion: loaderVersion || null },
      async () => {
        await wait(220)
        return { taskId: `preview-${kind}-${gameVersion}`, versionId: `${gameVersion}-${kind}` }
      },
    )
  },

  listLoaderVersions(gameVersion: string, kind: string): Promise<LoaderVersionInfo[]> {
    return call(
      'list_loader_versions',
      { gameVersion, kind },
      async () => {
        await wait(180)
        return []
      },
    )
  },

  startOptifineInstall(params: {
    gameDir: string
    gameVersion: string
    installerPath: string
    javaPath?: string
  }): Promise<DownloadTaskInfo> {
    return call(
      'start_optifine_install',
      {
        gameDir: params.gameDir,
        gameVersion: params.gameVersion,
        installerPath: params.installerPath,
        javaPath: params.javaPath ?? null,
      },
      async () => {
        await wait(220)
        return {
          taskId: `preview-optifine-${params.gameVersion}`,
          versionId: `${params.gameVersion}-optifine`,
        }
      },
    )
  },

  cancelDownload(taskId: string): Promise<void> {
    return call('cancel_download', { taskId }, () => undefined)
  },

  searchModrinth(params: {
    projectType: string
    query: string
    gameVersion: string
    loader: string
    category: string
    offset?: number
    limit?: number
  }): Promise<ModrinthSearch> {
    return call(
      'search_modrinth',
      {
        projectType: params.projectType,
        query: params.query,
        gameVersion: params.gameVersion,
        loader: params.loader,
        category: params.category,
        offset: params.offset ?? 0,
        limit: params.limit ?? 20,
      },
      async () => {
        await wait(260)
        return {
          hits: [
            {
              projectId: 'preview-sodium',
              slug: 'sodium',
              title: 'Sodium（浏览器预览）',
              description: '这是浏览器里的示例卡片，桌面版会从 Modrinth 取真实结果。',
              categories: ['optimization'],
              clientSide: 'required',
              serverSide: 'unsupported',
              downloads: 0,
              follows: 0,
              iconUrl: '',
              dateModified: '',
              latestVersion: '',
              versions: [],
              gameVersions: [],
              loaders: ['fabric'],
              projectType: params.projectType,
            },
          ],
          offset: 0,
          limit: params.limit ?? 20,
          totalHits: 1,
        }
      },
    )
  },

  translateModrinth(projectIds: string[]): Promise<ModrinthTranslation[]> {    return call(
      'translate_modrinth',
      { projectIds },
      async () => {
        await wait(180)
        return projectIds.map((projectId) => ({
          projectId,
          translated: '',
          original: '',
          translatedAt: '',
        }))
      },
    )
  },

  startModrinthInstall(params: {
    projectId: string
    gameDir: string
    kind: string
    gameVersion: string
    loader: string
    versionId?: string
    targetName?: string
    threads?: number
  }): Promise<DownloadTaskInfo> {
    return call(
      'start_modrinth_install',
      {
        projectId: params.projectId,
        gameDir: params.gameDir,
        kind: params.kind,
        gameVersion: params.gameVersion,
        loader: params.loader,
        versionId: params.versionId ?? null,
        targetName: params.targetName ?? null,
        threads: params.threads ?? 8,
      },
      async () => {
        await wait(240)
        return { taskId: `preview-modrinth-${params.projectId}`, versionId: params.projectId }
      },
    )
  },

  fetchModrinthVersions(projectId: string): Promise<ModrinthVersionInfo[]> {    return call(
      'fetch_modrinth_versions',
      { projectId },
      async () => {
        await wait(260)
        return [
          {
            id: 'preview-version',
            name: '浏览器预览版本',
            versionNumber: '1.0.0',
            gameVersions: ['1.21.4', '1.21.1'],
            loaders: ['fabric'],
            datePublished: '2026-01-01T00:00:00Z',
            versionType: 'release',
            downloads: 0,
            files: [
              {
                filename: 'preview-mod.jar',
                url: '',
                size: 0,
                primary: true,
                sha1: '',
              },
            ],
          },
        ]
      },
    )
  },

  searchCurseForge(params: {
    projectType: string
    query: string
    gameVersion: string
    loader: string
    offset?: number
    limit?: number
  }): Promise<CurseForgeSearch> {
    return call(
      'search_curseforge',
      {
        projectType: params.projectType,
        query: params.query,
        gameVersion: params.gameVersion,
        loader: params.loader,
        offset: params.offset ?? 0,
        limit: params.limit ?? 20,
      },
      async () => {
        await wait(240)
        return { hits: [], totalHits: 0 }
      },
    )
  },

  fetchCurseForgeFiles(
    projectId: string,
    gameVersion: string,
    loader: string,
  ): Promise<ModrinthVersionInfo[]> {
    return call(
      'fetch_curseforge_files',
      { projectId, gameVersion, loader },
      async () => {
        await wait(240)
        return []
      },
    )
  },

  startCurseForgeInstall(params: {
    projectId: string
    fileId: string
    gameDir: string
    kind: string
    targetName?: string
  }): Promise<DownloadTaskInfo> {
    return call(
      'start_curseforge_install',
      {
        projectId: params.projectId,
        fileId: params.fileId,
        gameDir: params.gameDir,
        kind: params.kind,
        targetName: params.targetName ?? null,
      },
      async () => {
        await wait(220)
        return {
          taskId: `preview-curseforge-${params.projectId}`,
          versionId: `cf-${params.projectId}-${params.fileId}`,
        }
      },
    )
  },
  beginMicrosoftLogin(): Promise<DeviceCode> {
    return call(
      'begin_microsoft_login',
      undefined,
      async () => {
        await wait(300)
        return {
          sessionId: 'browser-preview',
          userCode: 'PREVIEW1',
          verificationUri: 'https://www.microsoft.com/link',
          expiresIn: 900,
          interval: 5,
          message: '浏览器预览不会真的打开微软登录；桌面端才会。',
        }
      },
    )
  },

  pollMicrosoftLogin(sessionId: string): Promise<LoginPoll> {
    return call(
      'poll_microsoft_login',
      { sessionId },
      async () => {
        await wait(300)
        return {
          status: 'pending',
          account: null,
          message: '浏览器预览里，这扇门一直停在等待的样子。',
        }
      },
    )
  },

  restoreMicrosoftLogin(): Promise<AccountState> {
    return call('restore_microsoft_login', undefined, () => ({
      connected: false,
      account: null,
      expiresIn: 0,
    }))
  },

  getAccountState(): Promise<AccountState> {
    return call('account_state', undefined, () => ({
      connected: false,
      account: null,
      expiresIn: 0,
    }))
  },

  logoutAccount(): Promise<void> {
    return call('logout_account', undefined, () => undefined)
  },

  exportInstance(gameDir: string, instanceId: string): Promise<ExportResult> {
    return call(
      'export_instance',
      { gameDir, instanceId },
      async () => {
        await wait(400)
        return {
          path: '（浏览器预览不会真的写出文件）',
          files: 0,
          bytes: 0,
        }
      },
    )
  },

  exportMrpack(gameDir: string, instanceId: string): Promise<ExportResult> {
    return call(
      'export_mrpack',
      { gameDir, instanceId },
      async () => {
        await wait(400)
        return {
          path: '（浏览器预览不会真的写出文件）',
          files: 0,
          bytes: 0,
        }
      },
    )
  },

  importModpack(
    gameDir: string,
    archivePath: string,
    name?: string,
  ): Promise<ImportResult> {
    return call(
      'import_modpack',
      { gameDir, archivePath, name },
      async () => {
        await wait(500)
        return {
          name: name || 'preview-pack',
          targetDir: '（浏览器预览不会真的解开）',
          files: 0,
          missing: [],
          reportPath: '',
        }
      },
    )
  },

  setResourceEnabled(gameDir: string, path: string, enabled: boolean): Promise<ResourceEntry> {
    return call('set_resource_enabled', { gameDir, path, enabled })
  },

  deleteResources(gameDir: string, paths: string[]): Promise<number> {
    return call('delete_resources', { gameDir, paths })
  },

  deleteInstance(gameDir: string, instanceId: string): Promise<void> {
    return call('delete_instance', { gameDir, instanceId })
  },

  loadInstanceSettings(gameDir: string, instanceId: string): Promise<InstanceSettings> {
    return call('load_instance_settings', { gameDir, instanceId })
  },

  saveInstanceSettings(
    gameDir: string,
    instanceId: string,
    settings: InstanceSettings,
  ): Promise<void> {
    return call('save_instance_settings', { gameDir, instanceId, settings })
  },

  setInstanceIsolation(
    gameDir: string,
    instanceId: string,
    enabled: boolean,
  ): Promise<IsolationResult> {
    return call('set_instance_isolation', { gameDir, instanceId, enabled })
  },

  readLogTail(gameDir: string, maxLines = 240): Promise<LogTail> {
    return call(
      'read_log_tail',
      { gameDir, maxLines },
      async () => {
        await wait(120)
        return {
          path: `${gameDir}/logs/latest.log`,
          lines: [
            '[涟漪] 现在只是浏览器里的预览，人家还没有真正推开那扇门……',
            '[涟漪] 用桌面版启动一次游戏，这一页就会留下世界的心跳啦。',
          ],
          truncated: false,
        }
      },
    )
  },

  readLatestCrashReport(gameDir: string): Promise<CrashReport | null> {
    return call('read_latest_crash_report', { gameDir }, () => null)
  },

  revealPath(path: string): Promise<void> {    return call('reveal_path', { path }, () => undefined)
  },

  openUrl(url: string): Promise<void> {
    return call('open_url', { url }, () => {
      window.open(url, '_blank', 'noopener,noreferrer')
    })
  },

  launchInstance(
    gameDir: string,
    instanceId: string,
    options: {
      javaPath: string
      memoryMb: number
      username: string
      width: number
      height: number
      extraJvmArgs: string
      extraGameArgs: string
      javaMajor: number
      accountMode: string
      authlibAgentPath: string
      authlibServerUrl: string
      gcMode: string
      memoryOptimize: boolean
      preLaunchCommand: string
      serverLogin: string
      disableLwjglUnsafe: boolean
      useHighPerformanceGpu: boolean
    },
  ): Promise<LaunchResult> {
    return call(
      'launch_instance',
      {
        gameDir,
        instanceId,
        options: JSON.stringify(options),
      },
      () => {
        throw new Error('现在只是浏览器里的预览，门还推不开呢……伙伴用桌面版试试，好吗？')
      },
    )
  },

  webviewHeartbeat(): Promise<void> {
    return call('webview_heartbeat', {}, () => undefined)
  },

  cancelLaunch(pid: number): Promise<void> {
    return call('cancel_launch', { pid })
  },
}
