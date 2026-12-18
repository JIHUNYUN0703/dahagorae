// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest'
import mark from '../../assets/icon.svg'
import { drawCard } from '../src/cardImage'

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
  await drawCard({ lines: [], summary: [], attention: [], memo: null })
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
