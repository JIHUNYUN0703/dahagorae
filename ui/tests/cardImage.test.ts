// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest'
import mark from '../../assets/icon.svg'
import { drawCard } from '../src/cardImage'
import { cardFixture, sample } from './cardFixture'
import { longCard } from './stressCard'

afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
  Reflect.deleteProperty(document, 'fonts')
})

it('uses the sidebar whale and right-aligns the full Korean brand in the exported PNG', async () => {
  const image = { src: '', decode: vi.fn(async () => {}) }
  vi.stubGlobal(
    'Image',
    class {
      constructor() {
        return image
      }
    },
  )
  Object.defineProperty(document, 'fonts', {
    configurable: true,
    value: { load: vi.fn(async () => []), ready: Promise.resolve() },
  })
  const ctx = {
    measureText: (s: string) => ({ width: s.length * 20 }),
    fillText: vi.fn(),
    drawImage: vi.fn(),
    beginPath: vi.fn(),
    roundRect: vi.fn(),
    fill: vi.fn(),
    scale: vi.fn(),
  }
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
    ctx as unknown as CanvasRenderingContext2D,
  )
  const encoded = vi
    .spyOn(HTMLCanvasElement.prototype, 'toDataURL')
    .mockReturnValue('data:image/png;base64,AA==')
  await drawCard(cardFixture)
  expect(image.src).toBe(mark)
  expect(image.decode).toHaveBeenCalledOnce()
  expect(ctx.drawImage).toHaveBeenCalledOnce()
  const [logo, left, top, width, height] = ctx.drawImage.mock.calls[0]
  expect(logo).toBe(image)
  expect(width).toBe(height)
  expect(width).toBeGreaterThanOrEqual(30)
  const [brand, x, y] = ctx.fillText.mock.calls[1]
  expect(brand).toBe('다하고래')
  expect(x + ctx.measureText(brand).width).toBe(690 - 28)
  expect(left + width).toBeLessThan(x)
  expect(Math.abs(top + height / 2 - y)).toBeLessThanOrEqual(2)
  expect(encoded).toHaveBeenCalledExactlyOnceWith('image/png')
})

it.each([
  ['Rust sample', sample],
  ['long names, eight DIMMs, mixed multiline memo and many findings', longCard(sample)],
] as const)('does not truncate or overlap card content for %s', async (_, data) => {
  vi.stubGlobal(
    'Image',
    class {
      async decode() {}
    },
  )
  vi.stubGlobal('Path2D', class {})
  Object.defineProperty(document, 'fonts', {
    configurable: true,
    value: { load: async () => [], ready: Promise.resolve() },
  })
  const text: { value: string; left: number; right: number; y: number; size: number }[] = []
  let scale = 0
  const noop = () => {}
  const ctx = {
    font: '',
    measureText(s: string) {
      // A deliberately wide font forces both long-token and badge wrapping.
      return { width: Array.from(s).length * parseFloat(this.font.split(' ')[1]) * 1.12 }
    },
    fillText(value: string, left: number, y: number) {
      text.push({
        value,
        left,
        right: left + this.measureText(value).width,
        y,
        size: parseFloat(this.font.split(' ')[1]),
      })
    },
    roundRect(x: number, _y: number, w: number) {
      expect(x + w).toBeLessThanOrEqual(691)
    },
    scale(x: number) {
      if (!scale) scale = x
    },
    save: noop,
    restore: noop,
    translate: noop,
    stroke: noop,
    drawImage: noop,
    beginPath: noop,
    fill: noop,
  }
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
    ctx as unknown as CanvasRenderingContext2D,
  )
  const encoded = vi
    .spyOn(HTMLCanvasElement.prototype, 'toDataURL')
    .mockReturnValue('data:image/png;base64,AA==')
  await drawCard(data)
  const canvas = encoded.mock.contexts[0] as HTMLCanvasElement
  expect(canvas.height).toBeLessThanOrEqual(8192)
  expect(canvas.width).toBeLessThanOrEqual(2048)
  const all = text
    .map((t) => t.value)
    .join('')
    .replaceAll(/\s/g, '')
  expect(data.version).toBe('0.3.1 HF3')
  expect(all).toContain('다하고래v0.3.1HF3')
  for (const expected of [
    ...data.lines.flatMap((l) => (l.detail ? [l.title, l.value, l.detail] : [l.title, l.value])),
    ...data.assessment.summary.map((c) => c.label + ' ' + c.count),
    ...data.assessment.components.map((f) => f.message),
    ...data.assessment.attention,
    data.assessment.verdict,
    data.assessment.componentSummary,
    data.version,
    data.detectedAt,
    data.memo!,
    '사용자 작성',
    ...data.assessment.scope,
  ])
    expect(all).toContain(expected.replaceAll(/\s/g, ''))
  for (const [i, t] of text.entries()) {
    expect(t.right).toBeLessThanOrEqual(690 - 28)
    expect(t.left).toBeGreaterThanOrEqual(28)
    expect(t.y + t.size / 2).toBeLessThan(canvas.height / scale)
    for (const b of text.slice(0, i)) {
      if (Math.abs(t.y - b.y) < (t.size + b.size) / 2)
        expect(t.left >= b.right || b.left >= t.right, t.value + ' / ' + b.value).toBe(true)
    }
  }
})
