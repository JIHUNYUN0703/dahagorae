// Regenerate after updating the lockfiles. No network access at build or run time.
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'

const root = fileURLToPath(new URL('../../', import.meta.url))
const group = () => ({ records: [], texts: [], canonical: new Map() })
const app = group()
const toolchain = group()
const read = (path) => readFileSync(path, 'utf8').replace(/\r\n?/g, '\n').trim()
const json = (path) => JSON.parse(read(path))
function append({ records, texts, canonical }, name, license, url, pages) {
  if (!license || !pages.length || pages.some((page) => !page.trim()))
    throw Error('Missing license for ' + name)
  const sections = pages.map((page) => {
    const key = page.replace(/\s+/g, ' ')
    if (!canonical.has(key)) canonical.set(key, texts.push(page) - 1)
    return canonical.get(key)
  })
  records.push({ name, license, url, sections: [...new Set(sections)] })
}
function licenses(path) {
  return readdirSync(path)
    .filter((file) => /^(licen[cs]e|copying|copyright|notice|third-party-license)/i.test(file))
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
function byName(name) {
  return info.packages.find((p) => p.name === name)
}
// Keep the normal dependency graph separate from build-only tools. These
// groups describe Cargo resolution, not which symbols survived linking.
const normal = new Set()
const nodes = new Map(info.resolve.nodes.map((node) => [node.id, node]))
function visit(id) {
  if (normal.has(id)) return
  normal.add(id)
  for (const dep of nodes.get(id).deps) if (dep.dep_kinds.some((k) => k.kind === null)) visit(dep.pkg)
}
visit(byName('dahagorae').id)
const crates = info.packages.filter((p) => p.source)
for (const p of crates) {
  const dir = dirname(p.manifest_path)
  let pages = licenses(dir)
  if (p.name === 'regex-syntax') pages.push(read(join(dir, 'src/unicode_tables/LICENSE-UNICODE')))
  if (p.name === 'tracing-core') pages.push(read(join(dir, 'src/spin/LICENSE')))
  if (!pages.length) {
    // Verified at the revisions in .cargo_vcs_info.json. Recheck on upgrade.
    if (p.name === 'alloc-stdlib' && p.version === '0.3.0')
      pages = [read(join(root, 'ui/scripts/alloc-stdlib-LICENSE.txt'))]
    if (p.name === 'selectors' && p.version === '0.41.0' && p.license === 'MPL-2.0')
      pages = [read(join(root, 'ui/scripts/MPL-2.0.txt'))]
    if (
      ['webview2-com 0.39.1', 'webview2-com-sys 0.39.1', 'webview2-com-macros 0.8.1'].includes(
        p.name + ' ' + p.version,
      )
    )
      pages = [read(join(root, 'ui/scripts/webview2-LICENSE.txt'))]
  }
  if (p.license === 'MPL-2.0') {
    pages.unshift(
      '이 MPL 구성 요소의 변경하지 않은 원본 소스를 무료로 받는 주소\nhttps://static.crates.io/crates/' +
        p.name +
        '/' +
        p.name +
        '-' +
        p.version +
        '.crate',
    )
  }
  if (p.name === 'tauri' || p.name === 'muda')
    pages.unshift(
      '다하고래 배포 빌드는 주석 또는 오류 메시지의 저장소 주소를 생략합니다. 라이선스 고지는 유지합니다.',
    )
  append(
    normal.has(p.id) ? app : toolchain,
    p.name + ' ' + p.version,
    p.license,
    'https://crates.io/crates/' + p.name + '/' + p.version,
    pages,
  )
}

// The SDK loader linked into the MSVC executable is not covered by the
// Rust bindings' MIT license. Match its bytes to Microsoft's NuGet package.
const loader = readFileSync(
  join(dirname(byName('webview2-com-sys').manifest_path), 'x64/WebView2LoaderStatic.lib'),
)
if (
  createHash('sha256').update(loader).digest('hex') !==
  '89c6b872783b8f6c3cedbff618adb42082d455c615453ae10cfc753f1e8f25d8'
)
  throw Error('Recheck Microsoft.Web.WebView2 SDK version and notices')
append(
  app,
  'Microsoft.Web.WebView2 1.0.3800.47 · WebView2LoaderStatic',
  'BSD-3-Clause',
  'https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47',
  ['LICENSE', 'NOTICE'].map((part) => read(join(root, 'ui/scripts/webview2-sdk-' + part + '.txt'))),
)

// rust-std is not in Cargo.lock. Include the compiler distribution's actual
// attribution and license pages, including the in-tree exceptions.
const rustc = (...args) => execFileSync('rustc', args, { cwd: root, encoding: 'utf8' }).trim()
const docs = join(rustc('--print', 'sysroot'), 'share/doc/rust')
const version = rustc('--version').split(' ')[1]
const library = read(join(docs, 'COPYRIGHT-library.html'))
// rust-docs repeats the visible h1 in the document title.
const body = library.match(/<body\b[^>]*>(.*?)<\/body>/is)?.[1]
if (!body) throw Error('Missing body in COPYRIGHT-library.html')
const plain = (s) =>
  s
    .replace(/<[^>]+>/g, '')
    .replace(/&#(\d+);/g, (_, n) => String.fromCodePoint(Number(n)))
    .trim()
const [intro, ...deps] = body.split('<h3>')
if (!deps.length || !intro.includes('in-tree-files')) throw Error('Review rust-docs notices layout')
const rustPages = [
  plain(intro).replace(/\n\s*\n/g, '\n'),
  ...['MIT', 'Apache-2.0', 'Unicode-3.0', 'LLVM-exception', 'BSD-2-Clause'].map((name) =>
    read(join(docs, 'licenses', name + '.txt')),
  ),
  ...deps.flatMap((section) => [
    plain(section.split('<details>')[0]).replace(/\n\s*\n/g, '\n'),
    ...Array.from(section.matchAll(/<pre>([\s\S]*?)<\/pre>/g), (m) => plain(m[1])),
  ]),
]
append(
  toolchain,
  'Rust Standard Library ' + version,
  'MIT OR Apache-2.0 · 구성 요소별 예외 포함',
  'https://rust-lang.org/policies/licenses/',
  rustPages,
)

for (const pkg of [
  'react',
  'react-dom',
  'scheduler',
  'lucide-react',
  '@tauri-apps/api',
  '@fontsource-variable/pretendard',
  'vite',
  'rolldown',
]) {
  const dir = join(root, 'ui/node_modules', pkg)
  const data = json(join(dir, 'package.json'))
  append(
    pkg === 'vite' || pkg === 'rolldown' ? toolchain : app,
    pkg + ' ' + data.version,
    pkg === 'lucide-react' ? 'ISC AND MIT (Feather)' : data.license,
    'https://www.npmjs.com/package/' + pkg + '/v/' + data.version,
    licenses(dir),
  )
}
for (const [name, { records, texts }] of Object.entries({
  'notices.json': app,
  'toolchain-notices.json': toolchain,
})) {
  records.sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0))
  const file = join(root, 'assets', name)
  const contents = JSON.stringify({ records, texts }, null, 2) + '\n'
  if (process.argv.includes('--check')) {
    if (read(file) !== contents.trim())
      throw Error('Review licenses and regenerate using npm run notices')
  } else writeFileSync(file, contents)
  console.log(name, records.length + ' components, ' + texts.length + ' distinct notice texts')
}
