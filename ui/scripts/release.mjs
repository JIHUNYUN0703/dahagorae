// Windows distribution build. All overrides are local to this invocation.
import { strictEqual } from 'node:assert'
import { execFileSync } from 'node:child_process'
import { cpSync, mkdirSync, readFileSync, realpathSync, renameSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { distributionImage } from './check-release.mjs'

const root = realpathSync(fileURLToPath(new URL('../../', import.meta.url)))
const target = join(root, 'target')
const scratch = join(target, 'release-inputs')
const arch = 'x86_64-pc-windows-msvc'
const env = { ...process.env, CARGO_TARGET_DIR: target }
const run = (command, args) =>
  execFileSync(command, args, { cwd: root, env, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 }).trim()

const compiler = run('rustc', ['-vV'])
strictEqual(compiler.match(/^host: (.+)$/m)?.[1], arch, 'Requires the Windows MSVC x64 toolchain')
const commit = compiler.match(/^commit-hash: ([0-9a-f]{40})$/m)[1]
const { packages } = JSON.parse(
  run('cargo', [
    'metadata',
    '--locked',
    '--format-version',
    '1',
    '--filter-platform',
    arch,
    '--features',
    'dahagorae/custom-protocol',
  ]),
)

// Use Cargo path overrides for the locked dependencies. Strip only development
// references in JS comments and the optional issue-reporting hint. Keep the
// actual scripts, license files, attribution and the registry cache intact.
mkdirSync(scratch, { recursive: true })
strictEqual(realpathSync(scratch), scratch)
function copyCrate(name) {
  const matches = packages.filter((p) => p.name === name && p.source?.startsWith('registry+'))
  strictEqual(matches.length, 1, 'Expected a single locked version of ' + name)
  const source = dirname(matches[0].manifest_path)
  const output = join(scratch, name + '-' + matches[0].version)
  cpSync(source, output, { recursive: true })
  return output
}
const tauri = copyCrate('tauri')
const muda = copyCrate('muda')
function omit(file, pattern, count) {
  const source = readFileSync(file, 'utf8')
  strictEqual(source.match(pattern)?.length, count, 'Review the updated crate before packaging ' + file)
  writeFileSync(file, source.replace(pattern, ''))
}
const jsReference = /https:\/\/github\.com\/[^\s)]+/g
for (const [script, count] of [
  ['scripts/ipc.js', 1],
  ['scripts/ipc-protocol.js', 1],
  ['src/window/scripts/drag.js', 2],
]) {
  const file = join(tauri, script)
  const lines = readFileSync(file, 'utf8').split(/\r?\n/)
  strictEqual(
    lines.filter((s) => s.trimStart().startsWith('//') && s.includes('https://github.com/')).length,
    count,
  )
  omit(file, jsReference, count)
}
omit(
  join(muda, 'src/accelerator/mod.rs'),
  /, if you feel like it should be, please report this to https:\/\/github\.com\/tauri-apps\/muda/g,
  1,
)
const config = join(scratch, 'distribution.toml')
writeFileSync(config, 'paths = ' + JSON.stringify([tauri, muda]) + '\n')

// Use Cargo's encoded form of RUSTFLAGS for paths containing spaces. rustc
// applies the last matching prefix, so place more specific prefixes last.
const home = homedir()
const prefixes = new Map([
  [home, 'home'],
  [resolve(env.CARGO_HOME || join(home, '.cargo')), 'dependencies'],
  [resolve(env.RUSTUP_HOME || join(home, '.rustup')), 'toolchain'],
  [run('rustc', ['--print', 'sysroot']), 'toolchain'],
  [root, 'app'],
  [scratch, 'dependencies'],
  [join('target', 'release-inputs'), 'dependencies'],
  ['crates', 'app'],
  ['src-tauri', 'desktop'],
  ['/rustc/' + commit, 'std'],
])
for (const pkg of packages) {
  if (pkg.source?.startsWith('registry+')) {
    prefixes.set(dirname(dirname(pkg.manifest_path)), 'dependencies')
  }
}
const flags = env.CARGO_ENCODED_RUSTFLAGS?.split('\x1f') ?? (env.RUSTFLAGS ?? '').split(/\s+/)
for (const [from, to] of [...prefixes].sort(([a], [b]) => a.length - b.length)) {
  for (const path of new Set([from, from.replaceAll('\\', '/')])) {
    flags.push('--remap-path-prefix=' + path + '=' + to)
  }
}
delete env.RUSTFLAGS
env.CARGO_ENCODED_RUSTFLAGS = flags.filter(Boolean).join('\x1f')

const cli = join(root, 'ui/node_modules/@tauri-apps/cli/tauri.js')
execFileSync(process.execPath, [cli, 'build', '--no-bundle', '--', '--locked', '--config', config], {
  cwd: root,
  env,
  stdio: 'inherit',
})

const exe = join(target, 'release', 'Dahagorae.exe')
const { image, replaced } = distributionImage(readFileSync(exe), commit)
if (replaced) {
  // Cargo hard-links its cached output. Publish a separate file atomically.
  const candidate = join(scratch, 'Dahagorae-' + process.pid + '.tmp')
  writeFileSync(candidate, image, { flag: 'wx' })
  renameSync(candidate, exe)
}
strictEqual(readFileSync(exe).equals(image), true)
console.log('Windows distribution verified. Normalized standard library prefixes:', replaced)
