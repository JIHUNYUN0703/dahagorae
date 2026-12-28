// npm run samples. Isolated headless rendering of the app with Tauri's mock IPC.
// No live inventory, external URLs, installation actions or clipboard access.
import { strict as assert } from 'node:assert'
import { execFileSync } from 'node:child_process'
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { build } from 'vite'
import react from '@vitejs/plugin-react'

const ui = fileURLToPath(new URL('../', import.meta.url))
const root = fileURLToPath(new URL('../../', import.meta.url))
const browser = [process.env['ProgramFiles'], process.env['ProgramFiles(x86)']]
  .filter(Boolean)
  .flatMap((dir) =>
    ['Google/Chrome/Application/chrome.exe', 'Microsoft/Edge/Application/msedge.exe'].map((s) =>
      join(dir, s),
    ),
  )
  .find(existsSync)
assert(browser, 'Install Edge or Chrome before generating documentation images')
const run = (tool, args) =>
  execFileSync(tool, args, {
    cwd: root,
    encoding: 'utf8',
    windowsHide: true,
    timeout: 120000,
    maxBuffer: 64 * 1024 * 1024,
    stdio: ['ignore', 'pipe', 'pipe'],
  })
const data = JSON.parse(
  run('cargo', ['run', '--quiet', '--locked', '-p', 'dahagorae-core', '--example', 'shipping_sample']),
)
const work = join(root, '.build')
mkdirSync(work, { recursive: true })
const base = realpathSync(work)
const scratch = mkdtempSync(join(base, 'sample-'))
const profile = join(scratch, 'profile')
const page = join(scratch, 'sample.html')
function render(scene, width, height, shot) {
  const args = [
    '--headless',
    '--no-first-run',
    '--disable-background-networking',
    '--disable-component-update',
    '--disable-sync',
    '--disable-extensions',
    '--disable-gpu',
    '--force-device-scale-factor=1',
    '--user-data-dir=' + profile,
    '--virtual-time-budget=4000',
    '--window-size=' + width + ',' + height,
    '--dump-dom',
  ]
  if (shot) args.push('--screenshot=' + shot)
  const dom = run(browser, [...args, pathToFileURL(page).href + '#' + scene])
  const result = dom.match(/<pre id="result">(.+?)<\/pre>/)
  if (result) {
    const payload = JSON.parse(result[1])
    assert(!payload.error, payload.error)
    return payload
  }
  const layout = dom.match(/data-qa="(.*?)"/)?.[1]
  assert.equal(layout, 'pass', scene + ' ' + width + 'px layout (' + layout + ')')
  assert(shot && existsSync(shot))
}
function validatePng(png) {
  assert.equal(png.toString('ascii', 1, 4), 'PNG')
  const w = png.readUInt32BE(16),
    h = png.readUInt32BE(20)
  assert(w > 0 && w <= 2048 && h > 0 && h <= 8192)
  assert(png.length > 10000)
  return png
}

try {
  await build({
    configFile: false,
    root: ui,
    base: './',
    plugins: [react()],
    logLevel: 'error',
    build: {
      outDir: scratch,
      emptyOutDir: false,
      cssCodeSplit: false,
      rolldownOptions: {
        input: join(ui, 'tests/sampleView.tsx'),
        output: {
          format: 'iife',
          codeSplitting: false,
          entryFileNames: 'view.js',
          assetFileNames: '[name][extname]',
        },
      },
    },
  })
  const css = readdirSync(scratch).find((f) => f.endsWith('.css'))
  assert(css)
  writeFileSync(
    page,
    `<!doctype html><html lang="ko"><meta charset="utf-8">
    <link href="./${css}" rel="stylesheet"><div id="root"></div>
    <script id="input" type="application/json">${JSON.stringify(data).replaceAll('<', '\\u003c')}</script>
    <script src="./view.js"></script></html>`,
  )
  const cards = render('cards', 1200, 820)
  assert.equal(cards.same, true, 'Shared card must be identical in both themes')
  const png = (url) => validatePng(Buffer.from(url.split(',')[1], 'base64'))
  const normal = png(cards.normal)
  const long = png(cards.long)
  const screens = new Map()
  for (const [scene, name, height] of [
    ['utility', 'utility-center', 900],
    ['inspection', 'inspection', 1080],
    ['history', 'work-history', 900],
  ]) {
    const shot = join(scratch, scene + '.png')
    render(scene, 1200, height, shot)
    screens.set(name, validatePng(readFileSync(shot)))
  }
  // Exercise the minimum window and a compact sidebar layout. CSS viewport
  // dimensions do not substitute for the independent Windows DPI checks.
  for (const scene of [
    'utility',
    'inspection',
    'history',
    'shipping',
    'terms',
    'diagnostics',
    'unlinked',
    'recovery',
  ]) {
    for (const [width, height] of [
      [580, 480],
      [960, 640],
    ]) {
      render(scene, width, height, join(work, scene + '-' + width + '.png'))
    }
  }
  // Publish only a complete set. Stress images stay outside the repository.
  writeFileSync(join(work, 'long-card.png'), long)
  const sample = join(root, 'verification', 'shipping-card-sample')
  writeFileSync(sample + '.json', JSON.stringify(data.card, null, 2) + '\n')
  writeFileSync(sample + '.txt', data.text.replaceAll('\r\n', '\n') + '\n')
  writeFileSync(sample + '.png', normal)
  for (const [name, image] of screens)
    writeFileSync(join(root, 'docs/screenshots', name + '.png'), image)
  console.log(
    'Rust + React + Canvas samples verified. Same light/dark export. PNG bytes:',
    normal.length,
    long.length,
  )
} finally {
  // Only our newly allocated, direct child of the scratch directory.
  if (dirname(realpathSync(scratch)) === base && realpathSync(scratch) === scratch)
    rmSync(scratch, { recursive: true, force: true, maxRetries: 3 })
}
