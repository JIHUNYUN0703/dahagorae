import type { Card } from '../src/model'

// Canvas stress input only. No inventory or installer calls are made.
export function longCard(sample: Card): Card {
  const labels = ['CPU', 'GPU 1', 'GPU 2', '물리 디스크 1', '물리 디스크 2', '물리 디스크 3', 'RAM']
  const lines = labels.map((title, i) => {
    const kind = (['cpu', 'gpu', 'gpu', 'disk', 'disk', 'disk', 'ram'] as const)[i]
    return {
      title,
      kind,
      value: kind === 'ram' ? '128 GiB' : (title + ' 매우 긴 모델명 ABCDEFGHIJKLMNOPQRSTU').repeat(6),
      detail: kind === 'ram' ? '설정 속도 ' + Array(8).fill('5600 MHz (WMI)').join(' / ') : '미확인',
    }
  })
  const components = lines.map((line, i) => ({
    ...sample.assessment.components[0],
    target: line.title,
    part: line.kind,
    level: i < 3 ? ('warning' as const) : ('unknown' as const),
    message: line.title + ' ' + '확인이 필요한 항목 '.repeat(11).trimEnd(),
  }))
  return {
    ...sample,
    lines,
    memo: ('메모 설정 CPU 확인\n' + '가A한B'.repeat(40)).slice(0, 160),
    assessment: {
      ...sample.assessment,
      components,
      componentSummary: '경고 3건 · 미확인 4건',
      attention: [
        '경고  장치 드라이버 상태',
        '미확인  메모리 클럭, 메모리 모듈 구성',
        '확인 권장  모니터 주사율',
        '안내  Secure Boot 비활성',
      ],
      summary: [
        { level: 'good', label: '정상', count: 2 },
        { level: 'review', label: '확인 권장', count: 1 },
        { level: 'warning', label: '경고', count: 1 },
        { level: 'info', label: '안내', count: 1 },
        { level: 'unknown', label: '미확인', count: 2 },
      ],
    },
  }
}
