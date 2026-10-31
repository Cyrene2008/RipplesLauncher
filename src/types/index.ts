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
  versionDir: string
  modCount: number
  resourcePackCount: number
  shaderPackCount: number
  saveCount: number
  lastModified: number
  hasAssets: boolean
  javaVersion: number
}

export interface InstanceSettings {
  javaMode: 'auto' | 'custom'
  javaPath: string
  memoryMb: number | null
  jvmArgs: string
  gameArgs: string
}

export interface ResourceEntry {
  name: string
  path: string
  enabled: boolean
  size: number
  kind: 'mod' | 'resourcepack' | 'shaderpack' | 'datapack' | 'save'
  description: string
}

export interface LogTail {
  path: string
  lines: string[]
  truncated: boolean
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
