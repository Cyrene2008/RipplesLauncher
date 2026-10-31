import type { AppInfo, InstanceSummary, JavaInfo, ResourceEntry } from '@/types'

export const mockAppInfo: AppInfo = {
  name: 'RipplesLauncher',
  version: '26.0.0',
  identifier: 'com.cyrene.rippleslauncher',
  tauriVersion: '2.x',
  os: 'Windows',
  arch: 'x86_64',
}

export const mockJavaList: JavaInfo[] = [
  {
    path: 'C:\\Program Files\\Eclipse Adoptium\\jdk-21\\bin\\java.exe',
    version: '21.0.4',
    vendor: 'Eclipse Adoptium',
    major: 21,
    architecture: 'x86_64',
    is64Bit: true,
  },
  {
    path: 'C:\\Program Files\\Java\\jdk-17\\bin\\java.exe',
    version: '17.0.12',
    vendor: 'Oracle',
    major: 17,
    architecture: 'x86_64',
    is64Bit: true,
  },
]

export const mockInstances: InstanceSummary[] = [
  {
    id: '1.21.4-fabric',
    name: '1.21.4-fabric',
    version: '1.21.4',
    loader: 'Fabric',
    gameDir: 'C:\\Users\\Admin\\AppData\\Roaming\\.minecraft',
    contentDir: 'C:\\Users\\Admin\\AppData\\Roaming\\.minecraft',
    versionDir: 'C:\\Users\\Admin\\AppData\\Roaming\\.minecraft\\versions\\1.21.4-fabric',
    isolated: false,
    modCount: 18,
    resourcePackCount: 4,
    shaderPackCount: 2,
    saveCount: 6,
    lastModified: Date.now() / 1000 - 3600,
    lastLaunched: Date.now() / 1000 - 1800,
    hasAssets: true,
    javaVersion: 21,
  },
  {
    id: '1.20.1-forge',
    name: '1.20.1-forge',
    version: '1.20.1',
    loader: 'Forge',
    gameDir: 'C:\\Users\\Admin\\AppData\\Roaming\\.minecraft',
    contentDir: 'C:\\Users\\Admin\\AppData\\Roaming\\.minecraft',
    versionDir: 'C:\\Users\\Admin\\AppData\\Roaming\\.minecraft\\versions\\1.20.1-forge',
    isolated: false,
    modCount: 42,
    resourcePackCount: 2,
    shaderPackCount: 1,
    saveCount: 3,
    lastModified: Date.now() / 1000 - 86400,
    lastLaunched: Date.now() / 1000 - 7200,
    hasAssets: true,
    javaVersion: 17,
  },
]

export const mockResources: ResourceEntry[] = [
  {
    name: 'Sodium',
    path: 'C:\\Users\\Admin\\AppData\\Roaming\\.minecraft\\mods\\sodium.jar',
    enabled: true,
    size: 1_204_224,
    kind: 'mod',
    description: '本地依赖示例',
    modId: 'sodium',
    version: '0.5.11',
    dependencies: ['fabric-api'],
    loader: 'fabric',
  },
  {
    name: 'Iris',
    path: 'C:\\Users\\Admin\\AppData\\Roaming\\.minecraft\\mods\\iris.jar',
    enabled: true,
    size: 2_104_512,
    kind: 'mod',
    description: '本地依赖示例',
    modId: 'iris',
    version: '1.7.2',
    dependencies: ['sodium'],
    loader: 'fabric',
  },
]
