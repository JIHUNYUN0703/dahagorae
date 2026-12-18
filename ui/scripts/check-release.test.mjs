import { expect, test } from 'vitest'
import { distributionImage, verifyStrings } from './check-release.mjs'

test('release checks scan mixed-case bytes and UTF-16LE at either alignment', () => {
  for (const pattern of ['c:\\USERS', '\\uSeRs\\', '.T3', 'PROJECT-2', '.pDb', 'GitHub.COM']) {
    for (const encoding of ['ascii', 'utf16le']) {
      for (const offset of [0, 1]) {
        const file = Buffer.concat([Buffer.alloc(offset), Buffer.from(pattern, encoding)])
        expect(() => verifyStrings(file)).toThrow('offset ' + offset)
      }
    }
  }
  expect(() => verifyStrings(Buffer.from('Dahagorae.exe'))).not.toThrow()
  expect(() => verifyStrings(Buffer.from('.cargo-lock'))).not.toThrow()
  for (const path of ['.cargo\\registry', '.cargo/registry', 'cache\\registry\\src\\crate']) {
    expect(() => verifyStrings(Buffer.from(path))).toThrow('Unexpected')
  }
})

const commit = '1'.repeat(40)
const label = '/rustc/' + commit + '/library/core/src/lib.rs'
const pe = 0x80
const optional = pe + 24
const section = optional + 240
function fixture() {
  const image = Buffer.alloc(1024)
  image.write('MZ')
  image.writeUInt32LE(pe, 0x3c)
  image.write('PE', pe)
  image.writeUInt16LE(0x8664, pe + 4)
  image.writeUInt16LE(1, pe + 6)
  image.writeUInt16LE(240, pe + 20)
  image.writeUInt16LE(0x20b, optional)
  image.write('.rdata', section)
  image.writeUInt32LE(512, section + 16)
  image.writeUInt32LE(512, section + 20)
  image.writeUInt32LE(0x40000040, section + 36)
  image.write(label, 512)
  return image
}

test('only the compiler prefix changes and the original artifact stays intact', () => {
  const input = fixture()
  const { image, replaced } = distributionImage(input, commit)
  expect(replaced).toBe(1)
  expect(input.equals(fixture())).toBe(true)
  expect(image.length).toBe(input.length)
  expect(image.subarray(0, 512).equals(input.subarray(0, 512))).toBe(true)
  const suffix = 512 + label.indexOf('library/')
  expect(image.subarray(suffix).equals(input.subarray(suffix))).toBe(true)
  expect(distributionImage(image, commit).replaced).toBe(0)
})

test('release cleanup refuses signed images, symbols, executable data and unexpected paths', () => {
  const signed = fixture()
  signed.writeUInt32LE(1000, optional + 112 + 32)
  expect(() => distributionImage(signed, commit)).toThrow('signed file')
  const symbols = fixture()
  symbols.writeUInt32LE(1, pe + 16)
  expect(() => distributionImage(symbols, commit)).toThrow('COFF')
  const code = fixture()
  code.writeUInt32LE(0x60000020, section + 36)
  expect(() => distributionImage(code, commit)).toThrow('read-only')
  expect(() => distributionImage(fixture(), '0'.repeat(40))).toThrow('/rustc/')
})
