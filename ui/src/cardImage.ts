import { levelLabel, type Card, type Level, type PartKind } from './model'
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
    document.fonts.load(font(17, 660), 'PC 0123456789'),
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
  const a = data.assessment
  const inner = padding + 18
  const right = width - inner
  const stamp = layout(
    `감지 일시  ${data.detectedAt}   ·   다하고래 v${data.version}`,
    width - 2 * padding,
    13,
    520,
  )
  const header = 70 + stamp.length * 20
  // Lay out pills and wrapped messages using exactly the font used to paint them.
  ctx.font = font(15, 700)
  const captionWidth =
    Math.ceil(Math.max(measure('기본 설정 검수'), measure('부품 정보 확인'), measure('종합 결과'))) + 16
  const detailX = inner + captionWidth
  let x = detailX
  let top = 14
  const pills = a.summary.map(({ level, label, count }) => {
    const value = `${label} ${count}`
    ctx.font = font(14, 670)
    const w = Math.ceil(measure(value)) + 20
    if (x + w > right) {
      top += 33
      x = inner
    }
    const pill = { x, top, w, value, level }
    x += w + 7
    return pill
  })
  const attention = a.attention.flatMap((s) => layout(s, right - inner, 14, 500))
  const componentSummary = layout(a.componentSummary, right - detailX, 14, 620)
  const findings = a.components.map((f) => {
    const label = levelLabel[f.level]
    ctx.font = font(13, 670)
    const w = Math.ceil(measure(label)) + 16
    const lines = layout(f.message, right - inner - w - 10, 14, 580)
    return { label, w, lines, level: f.level }
  })
  const verdict = layout(a.verdict, right - detailX, 16, 730)
  const summaryHeight =
    top +
    36 +
    attention.length * 21 +
    4 +
    componentSummary.length * 23 +
    findings.reduce((h, f) => h + f.lines.length * 21 + 8, 0) +
    19 +
    verdict.length * 24 +
    14
  const memo = data.memo
    ? data.memo.split('\n').flatMap((line) => layout(line, width - 2 * padding, 15, 490))
    : []
  const scope = a.scope.flatMap((s) => layout(s, width - 2 * padding, 13, 520))
  const height =
    header +
    6 +
    rows.reduce((h, r) => h + r.height, 0) +
    summaryHeight +
    (memo.length ? 44 + memo.length * 22 : 0) +
    18 +
    scope.length * 19 +
    19
  // Stay inside the native clipboard decoder's limit, including unusually
  // long multi-device cards. Never truncate a finding to make the image fit.
  const scale = Math.min(2, Math.floor((8192 * 100) / height) / 100)
  if (scale < 1) throw new Error('이미지에 담을 수 있는 길이를 초과했습니다. 텍스트 복사를 이용하세요.')
  canvas.width = Math.ceil(width * scale)
  canvas.height = Math.ceil(height * scale)
  ctx.scale(scale, scale)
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
  rect(0, 0, canvas.width / scale, canvas.height / scale, 0, '#ffffff')
  text('PC 출고 카드', padding, 36, 26, 775, title)
  const brand = '다하고래'
  ctx.font = font(19, 760)
  const brandX = width - padding - Math.ceil(measure(brand))
  ctx.drawImage(mark, brandX - 39, 20, 32, 32)
  text(brand, brandX, 37, 19, 760, title)
  stamp.forEach((s, i) => text(s, padding, 64 + i * 20, 13, 520, secondary))
  let y = header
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
  text('기본 설정 검수', inner, y + 28, 15, 700, title)
  for (const pill of pills) {
    rect(pill.x, y + pill.top, pill.w, 27, 7, badges[pill.level][0])
    text(pill.value, pill.x + 10, y + pill.top + 14, 14, 670, badges[pill.level][1])
  }
  y += top + 36
  for (const s of attention) {
    text(s, inner, y + 10, 14, 500, secondary)
    y += 21
  }
  y += 4
  text('부품 정보 확인', inner, y + 11, 15, 700, title)
  for (const s of componentSummary) {
    text(s, detailX, y + 11, 14, 620, title)
    y += 23
  }
  for (const f of findings) {
    y += 8
    rect(inner, y - 1, f.w, 23, 6, badges[f.level][0])
    text(f.label, inner + 8, y + 10, 13, 670, badges[f.level][1])
    for (const s of f.lines) {
      text(s, inner + f.w + 10, y + 10, 14, 580, title)
      y += 21
    }
  }
  rect(inner, y + 9, right - inner, 1, 0, line)
  y += 19
  text('종합 결과', inner, y + 12, 15, 700, title)
  for (const s of verdict) {
    text(s, detailX, y + 12, 16, 730, a.level === 'unknown' ? badges.review[1] : badges[a.level][1])
    y += 24
  }
  y += 14
  if (memo.length) {
    text('사용자 작성 · 벤치마크 / 세팅 메모', padding, y + 27, 15, 700, title)
    memo.forEach((s, i) => text(s, padding, y + 54 + 22 * i, 15, 490, secondary))
    y += 44 + memo.length * 22
  }
  scope.forEach((s, i) => text(s, padding, y + 27 + i * 19, 13, 520, secondary))
  const image = canvas.toDataURL('image/png')
  if (!image.startsWith('data:image/png;base64,') || image.length > 16 * 1024 * 1024)
    throw new Error('이미지를 만들 수 없습니다. 텍스트 복사를 이용하세요.')
  return image
}
