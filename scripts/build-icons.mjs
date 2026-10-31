import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const sourcePath = path.join(root, 'node_modules', '@iconify-json', 'fluent', 'icons.json')
const outputPath = path.join(root, 'src', 'assets', 'fluent-icons.json')

const source = JSON.parse(fs.readFileSync(sourcePath, 'utf8'))
const iconPattern = /\b[a-z0-9]+(?:-[a-z0-9]+)*-(?:16|20|24|28|32|48)-(?:regular|filled)\b/g

const files = []
function walk(directory) {
  if (!fs.existsSync(directory)) return
  for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
    const full = path.join(directory, entry.name)
    if (entry.isDirectory()) {
      walk(full)
    } else if (/\.(vue|ts|js|mjs|tsx|jsx)$/.test(entry.name)) {
      files.push(full)
    }
  }
}

walk(path.join(root, 'src'))
walk(path.join(root, 'node_modules', 'vue-fluent-widgets', 'dist'))

const names = new Set()
for (const file of files) {
  const text = fs.readFileSync(file, 'utf8')
  for (const match of text.matchAll(iconPattern)) {
    names.add(match[0])
  }
}

// FluentIcon aliases resolve to these names even when a template only uses the short form.
const aliases = source.aliases ?? {}
for (const [name, alias] of Object.entries(aliases)) {
  if (names.has(name) && alias.parent) names.add(alias.parent)
}

const icons = {}
const aliasesOut = {}
const fallbackAliases = {
  'global-nav-button-20-regular': 'navigation-20-regular',
  'eye-hide-16-regular': 'eye-off-16-regular',
  'list-numbered-20-regular': 'list-20-regular',
}

for (const name of [...names].sort()) {
  if (source.icons[name]) {
    icons[name] = source.icons[name]
  } else if (aliases[name]) {
    aliasesOut[name] = aliases[name]
    if (aliases[name].parent) names.add(aliases[name].parent)
  } else if (fallbackAliases[name] && source.icons[fallbackAliases[name]]) {
    aliasesOut[name] = { parent: fallbackAliases[name] }
    icons[fallbackAliases[name]] = source.icons[fallbackAliases[name]]
  }
}

// A second pass for alias parents introduced above.
for (const name of [...names].sort()) {
  if (source.icons[name]) icons[name] = source.icons[name]
}

const collection = {
  prefix: source.prefix,
  icons,
  aliases: aliasesOut,
  width: source.width,
  height: source.height,
}

fs.mkdirSync(path.dirname(outputPath), { recursive: true })
fs.writeFileSync(outputPath, JSON.stringify(collection))
console.log(
  `Wrote ${Object.keys(icons).length} icons and ${Object.keys(aliasesOut).length} aliases to ${path.relative(root, outputPath)}`,
)
