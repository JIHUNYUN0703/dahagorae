import versionLabel from '../../assets/display-version.txt?raw'

export const displayVersion = versionLabel.trim()

export type Tab = 'inspect' | 'apps' | 'finish' | 'card'
export type Theme = 'system' | 'light' | 'dark'
export type Work = 'detect' | 'drivers' | 'scan' | 'queue' | 'read' | 'finish' | 'copy'
export type Level = 'good' | 'review' | 'warning' | 'info' | 'unknown'
export type PartKind = 'cpu' | 'gpu' | 'ram' | 'disk' | 'board'
export type Tool =
  'devices' | 'display' | 'disk' | 'tools' | 'appInstaller' | 'ieumOffice' | 'whale' | 'bandizip'
export type ToolTarget = Tool | { terms: string }
export type Fact = { label: string; value: string | null; bytes: string | null; source: string }
export type Part = {
  kind: PartKind
  title: string
  facts: Fact[]
  integrated: boolean | null
  kindSource: string | null
}
export type Check = { title: string; level: Level; detail: string; source: string; link: Tool | null }
export type Profile = { ryzen: boolean }
export type Finding = {
  code: string
  part: PartKind
  target: string
  level: Level
  message: string
  advice: string
}
export type Assessment = {
  level: Level
  verdict: string
  summary: { level: Level; label: string; count: number }[]
  attention: string[]
  componentSummary: string
  components: Finding[]
  scope: [string, string]
}
export type Report = {
  parts: Part[]
  checks: Check[]
  profile: Profile
  issues: string[]
  assessment: Assessment
}
export type DriverLink = {
  vendor: 'NVIDIA' | 'AMD' | 'Intel'
  url: string
  manual: boolean
  release?: { channel: 'gameReady' | 'studio' | 'security'; version: string }
}
export type DriverGuide = {
  model: string | null
  family: string | null
  windows: string | null
  failure?: 'timeout' | 'unavailable' | 'invalidResult'
  selection?: string
  links: DriverLink[]
}
export type DriverLookup = { drivers: DriverGuide[]; generation: number }
export type Inspection = DriverLookup & { report: Report; time: string }
export type ProbeProgress = { done: number; total: number; label: string }
export type Card = {
  lines: { title: string; kind: PartKind; value: string; detail: string | null }[]
  assessment: Assessment
  detectedAt: string
  version: string
  memo: string | null
}

export const whaleId = 'NAVER.Whale'
export type Source = 'winget' | 'direct' | 'ieumOffice'
export type App = {
  id: string
  name: string
  category: string
  description: string
  source: Source
  section: 'standard' | 'expert' | 'office' | 'custom'
  excludeFromSelectAll: boolean
  installer?: string
  targetVersion?: string
  packs: string[]
  alternate?: string
}
export type Availability = {
  id: string
  package?: string
  state: 'missing' | 'current' | 'installed' | 'update' | 'unlinked' | 'unknown' | 'unavailable'
  installed: string | null
  latest: string | null
  note: string
}
export type Versions = Record<string, Availability | undefined>
export type InstallRecovery = {
  items: {
    id: string
    running: boolean
    reboot: boolean
    exitUnconfirmed: boolean
    installed: string | null
    releaseToken: string | null
  }[]
  error: string | null
  resetToken: string | null
}
export type ScanProgress = { done: number; total: number; item: Availability }
export type Mode = 'ensure' | 'updates'
export type Phase =
  | 'queued'
  | 'checking'
  | 'installing'
  | 'updating'
  | 'succeeded'
  | 'skipped'
  | 'updateCheck'
  | 'needsCheck'
  | 'lookupError'
  | 'failed'
  | 'cancelled'
  | 'unconfirmed'
  | 'denied'
  | 'timedOut'
  | 'stopped'
export type Job = {
  id: string
  attempt: number
  phase: Phase
  message: string
  manualDownload?: boolean
  version: Availability | null
  reboot: boolean
}
export type QueueSnapshot = {
  batchId: number
  revision: number
  retries: number
  jobs: Job[]
  log: Pick<Job, 'id' | 'attempt' | 'phase' | 'message' | 'manualDownload'>[]
  mode: Mode
  done: number
  stopping: boolean
}
export type Queue = QueueSnapshot & {
  history?: QueueSnapshot[]
  blockedIds: string[]
  rebootRequired: boolean
}
export type Batch = { ids: string[]; mode: Mode; retryBatch?: number }

export type Group = 'extensions' | 'suggestions' | 'widgets' | 'search'
export type Kind = 'REG_SZ' | 'REG_DWORD'
export type Value = { Kind: Kind | 'missing' | 'unknown'; Data: string | null }
export type Entry = { name: string; path: string; kind: Kind; current: Value; target: Value }
export type Preset = {
  id: Group
  title: string
  selected: boolean
  readable: boolean
  changes: number
  values: Entry[]
}
export type Backup = { id: string; location: string; name: string; valid: boolean }
export type PreviewRow = { name: string; path: string; kind: Kind; before: Value; after: Value }
export type Preview = {
  ticket: number
  rows: PreviewRow[]
  point: boolean
  restore: boolean
}
export type Diff = {
  change: { Id: string; Before: Value; After: Value }
  path: string
  kind: Kind
  status: string
  actual: Value
}
export type Outcome = {
  success: boolean
  message: string
  backup: string | null
  restorePoint: string
  rows: Diff[]
  recoveryNeeded: boolean
}
export type Startup = {
  catalog: App[]
  catalogWarning: string | null
  driverFallback: DriverGuide
  inspection: Inspection | null
  availability: Availability[]
  queue: Queue | null
  recovery?: InstallRecovery
  result: Outcome | null
  active: Work | null
  elevated: boolean
  toolsReady: boolean
}

export const levelLabel: Record<Level, string> = {
  good: '정상',
  review: '확인 권장',
  warning: '경고',
  info: '안내',
  unknown: '미확인',
}
export const phaseLabel: Record<Phase, string> = {
  queued: '대기',
  checking: '버전 확인',
  installing: '설치 중',
  updating: '업데이트 중',
  succeeded: '완료',
  skipped: '건너뜀',
  updateCheck: '설치됨 · 업데이트 확인 필요',
  needsCheck: '확인 필요',
  lookupError: '조회 오류',
  failed: '실패',
  cancelled: '취소',
  unconfirmed: '확인 필요',
  denied: '권한 거부',
  timedOut: '시간 초과',
  stopped: '작업 중단',
}
export const sourceLabel: Record<Source, string> = {
  winget: 'WinGet',
  ieumOffice: '이음오피스 공식 릴리스',
  direct: 'Microsoft 직접 다운로드',
}
export const statusLabel: Record<Availability['state'], string> = {
  missing: '미설치',
  current: '최신',
  installed: '설치됨',
  unlinked: '설치됨 · 업데이트 확인 필요',
  update: '업데이트',
  unknown: '확인 필요',
  unavailable: '조회 오류',
}
export function needsReview(status?: Availability) {
  return status?.state === 'unlinked' || status?.state === 'unknown' || status?.state === 'unavailable'
}
export const toolLabel: Record<Tool, string> = {
  devices: '장치 관리자',
  display: '디스플레이 설정',
  disk: '디스크 관리',
  tools: '포터블 폴더',
  appInstaller: '앱 설치 관리자',
  ieumOffice: '이음오피스 공식 사이트',
  whale: '네이버 웨일 공식 다운로드',
  bandizip: '반디집 공식 다운로드',
}

export function officialDownload(id: string) {
  switch (id) {
    case whaleId:
      return { tool: 'whale', label: '웨일 공식 다운로드', host: 'whale.naver.com' } as const
    case 'Bandisoft.Bandizip':
      return { tool: 'bandizip', label: toolLabel.bandizip, host: 'kr.bandisoft.com' } as const
  }
}

export function valueText(v: Value) {
  switch (v.Kind) {
    case 'missing':
      return '값 없음'
    case 'unknown':
      return '미확인'
    case 'REG_SZ':
      return `"${v.Data}"`
    default:
      return v.Data ?? '미확인'
  }
}
export function clock(t: string) {
  return `${t.slice(9, 11)}:${t.slice(11, 13)}:${t.slice(13, 15)}`
}
export function detectedAt(t: string) {
  return /^\d{8}_\d{6}$/.test(t)
    ? `${t.slice(0, 4)}-${t.slice(4, 6)}-${t.slice(6, 8)} ${clock(t)}`
    : '미확인'
}
export function byId<T extends { id: string }>(items: T[]): Record<string, T> {
  return Object.fromEntries(items.map((item) => [item.id, item]))
}
export function filterApps(
  items: App[],
  term: string,
  category: string,
  filter: string,
  selected: string[],
  versions: Versions,
) {
  const needle = term.toLowerCase().trim().replaceAll(/\s/g, '')
  return items.filter((item) => {
    const haystack = [
      item.name,
      item.id,
      item.description,
      item.category,
      item.installer,
      sourceLabel[item.source],
      item.section === 'expert' ? '전문가 도구' : '',
    ]
      .join('')
      .toLowerCase()
      .replaceAll(/\s/g, '')
    const state = versions[item.id]?.state
    return (
      (!needle || haystack.includes(needle)) &&
      (!category || item.category === category) &&
      (!filter ||
        (filter === 'selected'
          ? selected.includes(item.id)
          : filter === 'portable'
            ? item.source === 'direct'
            : filter === 'actionable'
              ? state === 'missing' || state === 'update'
              : filter === 'issues'
                ? needsReview(versions[item.id])
                : state === filter || (filter === 'installed' && state === 'unlinked')))
    )
  })
}
