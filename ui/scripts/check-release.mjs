import { ok, strictEqual } from 'node:assert'

// Scan the entire file, including resources, raw sections and odd byte offsets.
// Fold ASCII letters only so compressed data can never shift the byte offsets.
export function verifyStrings(image) {
  const bytes = Buffer.from(image)
  for (let i = 0; i < bytes.length; i++) {
    if (bytes[i] >= 65 && bytes[i] <= 90) bytes[i] += 32
  }
  for (const text of [
    'C:\\Users',
    '\\Users\\',
    '.t3',
    'project-2',
    '.pdb',
    'github.com',
    '/users/',
    // Tauri checks the filename ".cargo-lock" at runtime. Check the cache directories.
    '.cargo\\',
    '.cargo/',
    '\\registry\\src\\',
    '/registry/src/',
    '.rustup',
    '/rustc/',
    '\\rustc\\',
    'release-inputs',
    'index.crates.io-',
  ]) {
    for (const encoding of ['ascii', 'utf16le']) {
      const offset = bytes.indexOf(Buffer.from(text.toLowerCase(), encoding))
      if (offset !== -1) throw Error('Unexpected ' + text + ' (' + encoding + ') at offset ' + offset)
    }
  }
}

// Precompiled std has virtual /rustc/<compiler commit>/library/ locations
// baked into panic messages before the application's rustc flags are applied.
// Normalize only that exact prefix in unsigned, read-only data. No change to
// string lengths, code, section layout, resources or the Cargo cache.
export function distributionImage(input, commit) {
  const image = Buffer.from(input)
  const u32 = (p) => image.readUInt32LE(p)
  const u16 = (p) => image.readUInt16LE(p)
  const pe = u32(0x3c)
  const optional = pe + 24
  const directories = optional + 112
  strictEqual(u16(0), 0x5a4d)
  strictEqual(u32(pe), 0x4550)
  strictEqual(u16(pe + 4), 0x8664)
  strictEqual(u16(optional), 0x20b)
  strictEqual(u32(pe + 12) | u32(pe + 16), 0, 'COFF symbols present')
  strictEqual(u32(optional + 64), 0, 'Expected an unsigned build before checksumming')
  strictEqual(u32(directories + 32) | u32(directories + 36), 0, 'Cannot process a signed file')
  const sections = optional + u16(pe + 20)
  const source = Buffer.from('/rustc/' + commit + '/')
  const neutral = Buffer.from('dependencies/standard-library/rust/windows-msvc/')
  strictEqual(source.length, neutral.length)
  let replaced = 0
  for (let i = 0; i < u16(pe + 6); i++) {
    const header = sections + i * 40
    if (image.toString('latin1', header, header + 8) !== '.rdata\0\0') continue
    strictEqual(u32(header + 36) & 0xe0000000, 0x40000000, 'Expected read-only data')
    const start = u32(header + 20)
    const data = image.subarray(start, start + u32(header + 16))
    const path = Buffer.concat([source, Buffer.from('library/')])
    for (let pos = data.indexOf(path); pos !== -1; pos = data.indexOf(path, pos + path.length)) {
      neutral.copy(data, pos)
      replaced++
    }
  }
  ok(!image.includes(Buffer.from('RSDS')), 'CodeView debug information found')
  verifyStrings(image)
  return { image, replaced }
}
