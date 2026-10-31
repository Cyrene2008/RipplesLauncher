export interface AppInfo {
  name: string
  version: string
  identifier: string
  tauriVersion: string
  os: string
  arch: string
}

export interface JavaInfo {
  path: string
  version: string
  vendor: string
  major: number
  architecture: string
  is64Bit: boolean
}

export interface InstanceSummary {
  id: string
  name: string
  version: string
  loader: string
  gameDir: string
  contentDir: string
  versionDir: string
  isolated: boolean
  modCount: number
  resourcePackCount: number
  shaderPackCount: number
  saveCount: number
  lastModified: number
  lastLaunched: number
  hasAssets: boolean
  javaVersion: number
}

export interface InstanceSettings {
  javaMode: 'auto' | 'custom'
  javaPath: string
  memoryMode: 'global' | 'auto' | 'custom'
  memoryMb: number | null
  memoryOptimize: boolean
  gcMode: 'auto' | 'g1' | 'g1_tuned' | 'zgc' | 'zgc_gen' | 'none'
  jvmArgs: string
  gameArgs: string
  preLaunchCommand: string
  serverLogin: 'inherit' | 'online' | 'offline'
  disableLwjglUnsafe: boolean
  useHighPerformanceGpu: boolean
}

export interface IsolationResult {
  isolated: boolean
  message: string
}

export interface LoaderVersionInfo {
  version: string
  label: string
  stable: boolean
}

export interface ResourceEntry {
  name: string
  path: string
  enabled: boolean
  size: number
  kind: 'mod' | 'resourcepack' | 'shaderpack' | 'datapack' | 'save'
  description: string
  icon?: string
  modId?: string | null
  version?: string | null
  dependencies?: string[]
  provides?: string[]
  breaks?: string[]
  gameVersions?: string[]
  loader?: string | null
}

export interface ModIssue {
  kind: 'duplicate' | 'missing-dependency' | 'disabled-dependency' | 'conflict' | string
  modName: string
  modId: string | null
  message: string
  dependency: string | null
}

export interface LogTail {
  path: string
  lines: string[]
  truncated: boolean
}

export interface CrashReport {
  path: string
  kind: string
  lines: string[]
  truncated: boolean
}

export interface ExportResult {
  path: string
  files: number
  bytes: number
}

export interface ImportResult {
  name: string
  targetDir: string
  files: number
  missing: string[]
  reportPath: string
}

export interface LaunchResult {
  pid: number
  command: string
  logPath: string
}

export interface LaunchExit {
  pid: number
  code: number | null
  success: boolean
  canceled: boolean
  logPath: string
}

export interface LaunchStage {
  pid: number
  stage: string
  progress: number
}

export interface AppNotice {
  severity: 'success' | 'warning' | 'error' | 'info'
  title: string
  message: string
}

export interface AccountProfile {
  name: string
  uuid: string
  skinUrl: string
  skinVariant: string
  xuid: string
  mode: string
}

export interface AccountState {
  connected: boolean
  account: AccountProfile | null
  expiresIn: number
}

export interface DeviceCode {
  sessionId: string
  userCode: string
  verificationUri: string
  expiresIn: number
  interval: number
  message: string
}

export interface LoginPoll {
  status: 'pending' | 'slow_down' | 'success'
  account: AccountProfile | null
  message: string
}

export interface VersionSummary {
  id: string
  kind: 'release' | 'snapshot' | 'old_beta' | 'old_alpha' | string
  url: string
  time: string
  releaseTime: string
}

export interface VersionCatalog {
  latestRelease: string
  latestSnapshot: string
  versions: VersionSummary[]
}

export interface DownloadTaskInfo {
  taskId: string
  versionId: string
}

export interface DownloadProgress {
  taskId: string
  versionId: string
  label: string
  doneBytes: number
  totalBytes: number
  doneFiles: number
  totalFiles: number
  status: string
}

export interface DownloadDone {
  taskId: string
  versionId: string
  status: string
}

export interface DownloadError {
  taskId: string
  versionId: string
  message: string
}

export interface ModrinthHit {
  projectId: string
  slug: string
  title: string
  description: string
  categories: string[]
  clientSide: string
  serverSide: string
  downloads: number
  follows: number
  iconUrl: string
  dateModified: string
  latestVersion: string
  versions: string[]
  gameVersions: string[]
  loaders: string[]
  projectType: string
}

export interface ModrinthSearch {
  hits: ModrinthHit[]
  offset: number
  limit: number
  totalHits: number
}

export interface ModrinthFileInfo {
  filename: string
  url: string
  size: number
  primary: boolean
  sha1: string
}

export interface ModrinthVersionInfo {
  id: string
  name: string
  versionNumber: string
  gameVersions: string[]
  loaders: string[]
  datePublished: string
  versionType: string
  downloads: number
  files: ModrinthFileInfo[]
}

export interface ModrinthTranslation {
  projectId: string
  translated: string
  original: string
  translatedAt: string
}

export interface CurseForgeHit {
  projectId: string
  slug: string
  title: string
  description: string
  iconUrl: string
  downloads: number
  gameVersions: string[]
  loaders: string[]
  projectType: string
}

export interface CurseForgeSearch {
  hits: CurseForgeHit[]
  totalHits: number
}

export interface InstallProject {
  source: 'modrinth' | 'curseforge'
  projectId: string
  slug: string
  title: string
  description: string
  iconUrl: string
  downloads: number
  gameVersions: string[]
  loaders: string[]
  projectType: string
}

export interface MemoryStatus {
  totalMb: number
  availableMb: number
  recommendedMb: number
}
