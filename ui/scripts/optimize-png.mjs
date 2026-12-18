// Repack only the production copy. Keep the original PNG, all ancillary
// chunks and the complete decompressed scanline stream byte-for-byte intact.
import { deepStrictEqual, strictEqual } from 'node:assert'
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { crc32, deflateSync, inflateSync } from 'node:zlib'

const assets = new URL('../dist/assets/', import.meta.url)
const files = readdirSync(assets).filter((name) => /^whale-bg-.*\.png$/.test(name))
strictEqual(files.length, 1, 'Expected a single production background')
const file = new URL(files[0], assets)
const png = readFileSync(file)
deepStrictEqual(png, readFileSync(new URL('../../whale-bg.png', import.meta.url)))

const chunks = []
let first, end
for (let offset = 8; offset < png.length;) {
  const size = png.readUInt32BE(offset)
  const next = offset + size + 12
  if (png.toString('ascii', offset + 4, offset + 8) === 'IDAT') {
    first ??= offset
    strictEqual(end ?? offset, offset, 'Non-contiguous PNG image data')
    chunks.push(png.subarray(offset + 8, next - 4))
    end = next
  }
  offset = next
}

const pixels = inflateSync(Buffer.concat(chunks))
const packed = deflateSync(pixels, { level: 6 })
deepStrictEqual(inflateSync(packed), pixels)
const idat = Buffer.alloc(packed.length + 12)
idat.writeUInt32BE(packed.length)
idat.write('IDAT', 4)
packed.copy(idat, 8)
idat.writeUInt32BE(crc32(idat.subarray(4, -4)), idat.length - 4)
const output = Buffer.concat([png.subarray(0, first), idat, png.subarray(end)])
if (output.length < png.length) writeFileSync(file, output)
