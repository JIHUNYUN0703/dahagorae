import { displayVersion, type Card } from '../src/model'
import publishedSample from '../../verification/shipping-card-sample.json'

// The Rust test compares this file with the actual IPC projection.
const { scope, ...assessment } = publishedSample.assessment
if (scope.length !== 2) throw new Error('검수 범위와 미실시 안내가 모두 필요합니다.')
export const sample = {
  ...publishedSample,
  assessment: { ...assessment, scope: [scope[0], scope[1]] as [string, string] },
} as Card

export const cardFixture: Card = {
  version: displayVersion,
  detectedAt: '2026-12-17 12:13:14',
  lines: [],
  assessment: {
    level: 'good',
    verdict: '점검 범위 내 특이사항 없음',
    summary: [{ level: 'good', label: '정상', count: 1 }],
    componentSummary: '특이사항 없음',
    components: [],
    attention: [],
    scope: ['Windows 기본 설정 및 부품 정보 기준', '온도·부하·하드웨어 안정성 테스트 미실시'],
  },
  memo: null,
}
