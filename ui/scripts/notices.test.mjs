import { readFileSync } from 'node:fs'
import { expect, test } from 'vitest'

const json = (file) => JSON.parse(readFileSync(new URL(file, import.meta.url), 'utf8'))
const records = ['notices.json', 'toolchain-notices.json'].flatMap((name) => {
  const { records, texts } = json('../../assets/' + name)
  return records.map((row) => ({ ...row, sections: row.sections.map((i) => texts[i]) }))
})

function notice(name) {
  const entry = records.find((row) => row.name.startsWith(name + ' '))
  expect(entry, name).toBeDefined()
  return entry.sections.join('\n')
}

test('ships readable license texts for the UI runtime, font and both icon copyrights', () => {
  const lock = json('../package-lock.json').packages
  for (const pkg of [...Object.keys(lock[''].dependencies), 'scheduler']) {
    const version = lock['node_modules/' + pkg].version
    expect(records.some((entry) => entry.name === pkg + ' ' + version)).toBe(true)
  }
  expect(notice('@fontsource-variable/pretendard')).toContain('SIL OPEN FONT LICENSE')
  expect(notice('lucide-react')).toContain('Lucide Icons and Contributors')
  expect(notice('lucide-react')).toContain('Cole Bemis')
  expect(new Set(records.map((row) => row.name)).size).toBe(records.length)
  for (const entry of records) {
    expect(entry.sections.length).toBeGreaterThan(0)
    for (const text of entry.sections) expect(text?.trim().length).toBeGreaterThan(0)
  }
})

test('preserves the loader SDK, Rust bindings, static library and nested notices separately', () => {
  const sdk = notice('Microsoft.Web.WebView2')
  expect(sdk).toContain('Copyright (C) Microsoft Corporation')
  expect(sdk).toContain('The ANTLR Project')
  expect(notice('webview2-com-sys')).toContain('Bill Avery')
  expect(notice('tauri')).toContain('Tauri Apps Contributors')
  expect(notice('Rust Standard Library')).toContain('The Rust Project Developers')
  expect(notice('regex-syntax')).toContain('Unicode Data Files')
  expect(notice('tracing-core')).toContain('Mathijs van de Nes')
})

test('shows the Rust standard library heading once and preserves its attribution', () => {
  const text = notice('Rust Standard Library')
  const heading = 'Copyright notices for The Rust Standard Library'
  expect(text.startsWith(heading + '\n')).toBe(true)
  expect(text.split('\n').filter((line) => line.trim() === heading)).toHaveLength(1)
  expect(text).toContain('Copyrights in the Rust Standard Library are retained by their contributors.')
  expect(text).toContain('The Rust Standard Library is dual-licensed under Apache 2.0 and MIT terms.')
})

test('points to the exact corresponding source release for every MPL dependency', () => {
  const mpl = records.filter((row) => row.license === 'MPL-2.0')
  expect(mpl.some((entry) => entry.name.startsWith('selectors '))).toBe(true)
  for (const entry of mpl) {
    const [name, version] = entry.name.split(' ')
    const text = notice(name)
    expect(text).toContain('Mozilla Public License Version 2.0')
    expect(text).toContain(`https://static.crates.io/crates/${name}/${name}-${version}.crate`)
  }
})
