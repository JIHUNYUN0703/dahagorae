// Regenerate after updating the lockfiles. No network access at build or run time.
import { execFileSync } from 'node:child_process'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'

const root = fileURLToPath(new URL('../../', import.meta.url))
const records = []
const texts = []
const canonical = new Map()
const read = (path) => readFileSync(path, 'utf8').replace(/\r\n?/g, '\n').trim()
const json = (path) => JSON.parse(read(path))
function append(name, license, url, pages) {
  if (!license || !pages.length) throw Error('Missing license for ' + name)
  const sections = pages.map((page) => {
    const key = page.replace(/\s+/g, ' ')
    if (!canonical.has(key)) canonical.set(key, texts.push(page) - 1)
    return canonical.get(key)
  })
  records.push({ name, license, url, sections })
}
function licenses(path) {
  return readdirSync(path)
    .filter((file) => /^(licen[cs]e|copying|notice)/i.test(file))
    .sort()
    .flatMap((file) => {
      const full = join(path, file)
      if (statSync(full).isDirectory())
        return readdirSync(full)
          .sort()
          .map((n) => read(join(full, n)))
      return [read(full)]
    })
}

const info = JSON.parse(
  execFileSync(
    'cargo',
    [
      'metadata',
      '--locked',
      '--offline',
      '--format-version',
      '1',
      '--filter-platform',
      'x86_64-pc-windows-msvc',
      '--features',
      'dahagorae/custom-protocol',
    ],
    { cwd: root, maxBuffer: 32 * 1024 * 1024 },
  ),
)
const seen = new Set()
function visit(id) {
  if (seen.has(id)) return
  seen.add(id)
  for (const dep of info.resolve.nodes.find((n) => n.id === id).deps)
    if (dep.dep_kinds.some((k) => k.kind === null)) visit(dep.pkg)
}
function byName(name) {
  return info.packages.find((p) => p.name === name)
}
visit(byName('dahagorae').id)
const crates = info.packages.filter((p) => p.source && seen.has(p.id))
for (const p of crates) {
  // Several crates do not ship the LICENSE at the root of their source repository.
  let pages = licenses(dirname(p.manifest_path))
  if (!pages.length) {
    if (p.name === 'alloc-stdlib') pages = licenses(dirname(byName('alloc-no-stdlib').manifest_path))
    if (p.name === 'selectors') pages = licenses(dirname(byName('cssparser').manifest_path))
    if (p.name.startsWith('webview2-com')) pages = [read(join(root, 'ui/scripts/webview2-LICENSE.txt'))]
  }
  append(
    p.name + ' ' + p.version,
    p.license,
    'https://crates.io/crates/' + p.name + '/' + p.version,
    pages,
  )
}
for (const pkg of [
  'react',
  'react-dom',
  'scheduler',
  'lucide-react',
  '@tauri-apps/api',
  '@fontsource-variable/pretendard',
  '@iconify-json/logos',
  '@iconify-json/simple-icons',
]) {
  const dir = join(root, 'ui/node_modules', pkg)
  const data = json(join(dir, 'package.json'))
  if (pkg.startsWith('@iconify-json/')) {
    const meta = json(join(dir, 'info.json'))
    append(meta.name + ' · ' + pkg + ' ' + data.version, meta.license.spdx, meta.author.url, [
      meta.author.name +
        '\n' +
        meta.license.title +
        '\n' +
        meta.license.url +
        '\n\nProduct names and logos are trademarks of their respective owners.',
    ])
  } else {
    append(
      pkg + ' ' + data.version,
      data.license,
      'https://www.npmjs.com/package/' + pkg + '/v/' + data.version,
      licenses(dir),
    )
  }
}
records.sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0))
writeFileSync(join(root, 'assets/notices.json'), JSON.stringify({ records, texts }, null, 2) + '\n')
console.log(records.length + ' components, ' + texts.length + ' distinct notice texts')
