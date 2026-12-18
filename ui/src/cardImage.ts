import type { Card, Level, PartKind } from './model'
import logo from '../../assets/icon.svg'

const title = '#132f4c',
  secondary = '#566b7f',
  accent = '#2474b5',
  line = '#d5e2ee'
const badges: Record<Level, [string, string]> = {
  good: ['#e6f6f1', '#11694f'],
  review: ['#fef4e5', '#8b5108'],
  warning: ['#fdecec', '#aa3030'],
  info: ['#eaf4fc', '#1d6096'],
  unknown: ['#edf3f8', '#566b7f'],
}
const font = (size: number, weight = 500) =>
  `${weight} ${size}px "Pretendard Variable","Malgun Gothic",sans-serif`

export function wrap(text: string, width: number, measure: (s: string) => number): string[] {
  const lines: string[] = []
  let row = ''
  for (const token of text.split(/(\s+)/).filter(Boolean)) {
    if (measure(row + token) <= width) {
      row += token
      continue
    }
    if (row.trim()) lines.push(row.trimEnd())
    row = ''
    for (const char of Array.from(token.trimStart())) {
      if (row && measure(row + char) > width) {
        lines.push(row)
        row = ''
      }
      row += char
    }
  }
  if (row.trim()) lines.push(row.trimEnd())
  return lines
}

const shapes: Record<PartKind, string> = {
  cpu: 'M5 5h14v14H5z M9 9h6v6H9z M9 2v3 M15 2v3 M9 19v3 M15 19v3 M2 9h3 M2 15h3 M19 9h3 M19 15h3',
  gpu: 'M2 5h20v13H2z M6 18v2h7v-2 M12 11.5a3.5 3.5 0 1 1-7 0 3.5 3.5 0 1 1 7 0 M16 10h3 M16 13h3',
  ram: 'M2 7h20v10H2z M6 7v6 M10 7v6 M14 7v6 M18 7v6 M6 17v3 M10 17v3 M14 17v3 M18 17v3',
  disk: 'M2 13l3-8h14l3 8v6H2z M2 13h20 M6 16h.2 M10 16h.2',
  board: 'M3 3h18v18H3z M6.5 6.5h7v7h-7z M17 7v6 M7 17h10',
}

export async function drawCard(data: Card): Promise<string> {
  const mark = new Image()
  mark.src = logo
  await Promise.all([
    mark.decode(),
    document.fonts.load(font(19, 760), 'PC 출고 카드 다하고래'),
    document.fonts.ready,
  ])
  const canvas = document.createElement('canvas')
  const ctx = canvas.getContext('2d')
  if (!ctx) throw new Error('카드 이미지를 만들 수 없습니다.')
  const width = 690
  const padding = 28
  const labelX = 60
  const contentX = 174
  const measure = (s: string) => ctx.measureText(s).width
  function layout(text: string, max: number, size: number, weight: number) {
    ctx!.font = font(size, weight)
    return wrap(text, max, measure)
  }
  const rows = data.lines.map((item) => {
    const values = layout(item.value, width - contentX - padding - 2, 17, 660)
    const notes = item.detail ? layout(item.detail, width - contentX - padding - 2, 14, 490) : []
    const labels = layout(item.title, contentX - labelX - 6, 15, 640)
    const height = Math.max(values.length * 23 + notes.length * 20, labels.length * 20, 28) + 21
    return { item, values, notes, labels, height }
  })
  const attention = data.attention.flatMap((s) => layout(s, width - 2 * padding - 36, 14, 500))
  const memo = data.memo
    ? data.memo.split('\n').flatMap((line) => layout(line, width - 2 * padding, 15, 490))
    : []
  const summaryHeight = 66 + attention.length * 21
  const height =
    76 +
    rows.reduce((h, r) => h + r.height, 0) +
    summaryHeight +
    (memo.length ? 47 + memo.length * 22 : 0) +
    padding
  if (height * 2 > 8192)
    throw new Error('이미지에 담을 수 있는 길이를 초과했습니다. 텍스트 복사를 이용하세요.')
  canvas.width = width * 2
  canvas.height = height * 2
  ctx.scale(2, 2)
  function rect(x: number, y: number, w: number, h: number, r: number, fill: string) {
    ctx!.beginPath()
    ctx!.roundRect(x, y, w, h, r)
    ctx!.fillStyle = fill
    ctx!.fill()
  }
  function text(value: string, x: number, y: number, size: number, weight: number, color: string) {
    ctx!.font = font(size, weight)
    ctx!.fillStyle = color
    ctx!.textBaseline = 'middle'
    ctx!.fillText(value, x, y)
  }
  rect(0, 0, width, height, 0, '#ffffff')
  text('PC 출고 카드', padding, 36, 26, 775, title)
  const brand = '다하고래'
  ctx.font = font(19, 760)
  const brandX = width - padding - Math.ceil(measure(brand))
  ctx.drawImage(mark, brandX - 39, 20, 32, 32)
  text(brand, brandX, 37, 19, 760, title)
  let y = 70
  for (const row of rows) {
    rect(padding, y, width - 2 * padding, 1, 0, line)
    const middle = y + row.height / 2
    ctx.save()
    ctx.translate(padding, middle - 11)
    ctx.scale(0.91, 0.91)
    ctx.strokeStyle = accent
    ctx.lineWidth = 1.9
    ctx.lineJoin = 'round'
    ctx.lineCap = 'round'
    ctx.stroke(new Path2D(shapes[row.item.kind]))
    ctx.restore()
    row.labels.forEach((s, i) =>
      text(s, labelX, middle + 1 + (i - (row.labels.length - 1) / 2) * 20, 15, 640, secondary),
    )
    let yy = middle + 1 - (row.values.length * 23 + row.notes.length * 20) / 2
    for (const s of row.values) {
      text(s, contentX, yy + 11.5, 17, 660, title)
      yy += 23
    }
    for (const s of row.notes) {
      text(s, contentX, yy + 10, 14, 490, secondary)
      yy += 20
    }
    y += row.height
  }
  y += 6
  rect(padding, y, width - 2 * padding, summaryHeight, 12, '#edf3f8')
  text('자동 검수', padding + 18, y + 30, 16, 700, title)
  let x = padding + 102
  for (const badge of data.summary) {
    const label = `${badge.label} ${badge.count}`
    ctx.font = font(14, 670)
    const w = Math.ceil(measure(label)) + 20
    rect(x, y + 16, w, 27, 7, badges[badge.level][0])
    text(label, x + 10, y + 30, 14, 670, badges[badge.level][1])
    x += w + 7
  }
  attention.forEach((s, i) => text(s, padding + 18, y + 59 + 21 * i, 14, 500, secondary))
  y += summaryHeight
  if (memo.length) {
    text('벤치마크 / 세팅 메모', padding, y + 27, 15, 700, title)
    memo.forEach((s, i) => text(s, padding, y + 54 + 22 * i, 15, 490, secondary))
  }
  return canvas.toDataURL('image/png')
}
