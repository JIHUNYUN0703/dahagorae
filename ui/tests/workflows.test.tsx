// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App } from '../src/App'
import { api, on } from '../src/bridge'
import type { App as Program, Availability, Inspection, Preset, Queue, Startup } from '../src/model'
import { filterApps, valueText } from '../src/model'
import { drawCard, wrap } from '../src/cardImage'

vi.mock('../src/cardImage', async (original) => ({
  ...(await original<typeof import('../src/cardImage')>()),
  drawCard: vi.fn(async () => 'data:image/png;base64,ZmFrZQ=='),
}))

vi.mock('../src/bridge', () => ({
  api: {
    startup: vi.fn(),
    detect: vi.fn(),
    lookupDrivers: vi.fn(),
    presets: vi.fn(),
    preview: vi.fn(),
    discard: vi.fn(async () => {}),
    apply: vi.fn(),
    install: vi.fn(),
    scan: vi.fn(),
    cancel: vi.fn(),
    backups: vi.fn(),
    restore: vi.fn(),
    card: vi.fn(),
    copy: vi.fn(),
    driver: vi.fn(async () => {}),
    tool: vi.fn(async () => {}),
  },
  on: vi.fn(async () => () => {}),
}))

const catalog: Program[] = [
  {
    id: 'Kakao.KakaoTalk',
    name: '카카오톡',
    description: 'PC 메신저',
    source: 'winget',
    section: 'standard',
    excludeFromSelectAll: false,
    category: '인터넷',
    packs: ['기본'],
  },
  {
    id: 'Bandisoft.Bandizip',
    name: '반디집',
    description: '압축 해제',
    source: 'winget',
    section: 'standard',
    excludeFromSelectAll: false,
    category: '문서',
    packs: ['기본'],
  },
  {
    id: 'procexp',
    name: 'Process Explorer',
    description: '프로세스 분석',
    source: 'direct',
    section: 'expert',
    excludeFromSelectAll: true,
    category: 'PC 점검',
    packs: [],
  },
  {
    id: 'autoruns',
    name: 'Autoruns',
    source: 'direct',
    section: 'expert',
    excludeFromSelectAll: true,
    category: 'PC 점검',
    description: '시작 프로그램',
    packs: [],
  },
  {
    id: 'OBSProject.OBSStudio',
    name: 'OBS Studio',
    source: 'winget',
    section: 'expert',
    excludeFromSelectAll: true,
    category: '미디어',
    description: '화면 녹화 및 방송 · 개별 선택',
    packs: [],
  },
  {
    id: 'ieumoffice',
    name: '이음오피스',
    source: 'ieumOffice',
    section: 'office',
    excludeFromSelectAll: true,
    category: '문서/오피스',
    description: '문서 편집',
    installer: 'IeumOffice-Setup-0.14.2.exe',
    targetVersion: '0.14.2',
    packs: [],
  },
  {
    id: 'Example.Viewer',
    name: '외부 앱',
    source: 'winget',
    section: 'custom',
    excludeFromSelectAll: true,
    category: '추가',
    description: '테스트',
    packs: [],
  },
]
const version: Availability = {
  id: 'Bandisoft.Bandizip',
  state: 'update',
  installed: '1',
  latest: '2',
  note: '확인',
}
const inspection: Inspection = {
  time: '20261217_121314',
  generation: 1,
  drivers: [
    {
      model: 'NVIDIA GeForce RTX 4080',
      family: 'GeForce RTX 40 Series',
      windows: 'Windows 11 Pro · 빌드 26100',
      links: [
        {
          vendor: 'NVIDIA',
          manual: true,
          url: 'https://www.nvidia.com/ko-kr/geforce/drivers/#manualSearchForm',
        },
      ],
    },
  ],
  report: {
    checks: [{ title: '주사율', level: 'good', detail: '60 Hz', source: '예시 API', link: 'display' }],
    parts: [
      {
        title: 'CPU',
        kind: 'cpu',
        integrated: null,
        kindSource: null,
        facts: [{ label: '모델명', value: '테스트 CPU', source: '제공자', bytes: null }],
        note: null,
      },
    ],
    issues: [],
    profile: { ryzen: false },
  },
}
const setting: Preset = {
  id: 'extensions',
  title: '파일 확장자 표시',
  selected: true,
  readable: true,
  changes: 1,
  values: [
    {
      name: 'HideFileExt',
      path: 'HKCU',
      kind: 'REG_DWORD',
      current: { Kind: 'REG_DWORD', Data: '1' },
      target: { Kind: 'REG_DWORD', Data: '0' },
    },
  ],
}
const initial: Startup = {
  catalog,
  catalogWarning: null,
  driverFallback: {
    model: null,
    family: null,
    windows: null,
    links: [
      { vendor: 'NVIDIA', manual: true, url: 'https://www.nvidia.com/ko-kr/drivers/' },
      { vendor: 'AMD', manual: true, url: 'https://www.amd.com/ko/support/download/drivers.html' },
      {
        vendor: 'Intel',
        manual: true,
        url: 'https://www.intel.co.kr/content/www/kr/ko/download-center/home.html',
      },
    ],
  },
  queue: null,
  result: null,
  active: null,
  inspection: null,
  availability: [],
  elevated: false,
  toolsReady: false,
}
beforeEach(() => {
  vi.resetAllMocks()
  vi.mocked(api.startup).mockResolvedValue(initial)
  vi.mocked(api.detect).mockResolvedValue(inspection)
  vi.mocked(api.lookupDrivers).mockResolvedValue({ generation: 7, drivers: [initial.driverFallback] })
  vi.mocked(api.presets).mockResolvedValue([setting])
  vi.mocked(api.scan).mockResolvedValue([version])
  vi.mocked(api.backups).mockResolvedValue([])
  vi.mocked(api.preview).mockResolvedValue({
    ticket: 7,
    point: true,
    restore: false,
    rows: [
      {
        name: 'HideFileExt',
        path: 'HKCU',
        kind: 'REG_DWORD',
        before: setting.values[0].current,
        after: setting.values[0].target,
      },
    ],
  })
  if (!HTMLDialogElement.prototype.showModal)
    HTMLDialogElement.prototype.showModal = function () {
      this.setAttribute('open', '')
    }
  if (!HTMLDialogElement.prototype.close)
    HTMLDialogElement.prototype.close = function () {
      this.removeAttribute('open')
    }
  if (!HTMLElement.prototype.scrollTo) HTMLElement.prototype.scrollTo = () => {}
})
afterEach(() => {
  cleanup()
  localStorage.clear()
})
const button = (name: string | RegExp) => screen.getByRole('button', { name })
async function open() {
  const user = userEvent.setup()
  render(<App />)
  await screen.findByRole('heading', { name: '유틸리티 센터' })
  return user
}

it('narrows localized search', () => {
  expect(filterApps(catalog, 'PC메신저', '', '', [], {})).toEqual([catalog[0]])
  expect(filterApps(catalog, '', '', 'selected', ['Bandisoft.Bandizip'], {})).toEqual([catalog[1]])
  expect(filterApps(catalog, '', '', 'portable', [], {})).toEqual([catalog[2], catalog[3]])
  expect(filterApps(catalog, '', '', 'update', [], { 'Bandisoft.Bandizip': version })).toEqual([
    catalog[1],
  ])
})
it('distinguishes missing, unknown, numeric zero and a string', () => {
  expect(valueText({ Kind: 'missing', Data: null })).toBe('값 없음')
  expect(valueText({ Kind: 'unknown', Data: null })).toBe('미확인')
  expect(valueText({ Kind: 'REG_DWORD', Data: '0' })).toBe('0')
  expect(valueText({ Kind: 'REG_SZ', Data: '0' })).toBe('"0"')
})
it('wraps long specs and Korean notes without truncation', () => {
  const s = '테스트메모한줄'.repeat(12)
  const lines = wrap(s, 10, (part) => part.length)
  expect(lines.join('')).toBe(s)
  expect(lines.every((l) => l.length <= 10)).toBe(true)
})
it('startup is offline, pack selection and search do not start installs', async () => {
  const user = await open()
  expect(api.scan).not.toHaveBeenCalled()
  expect(api.detect).not.toHaveBeenCalled()
  await user.click(button(/기본 필수/))
  expect(screen.getByRole('checkbox', { name: '카카오톡' }).getAttribute('aria-checked')).toBe('true')
  await user.type(screen.getByLabelText('앱 검색'), '반디집')
  expect(screen.queryByRole('checkbox', { name: '카카오톡' })).toBeNull()
  await user.click(button('선택 설치·업데이트'))
  expect(screen.getByRole('dialog').textContent).toContain('2개 앱')
  expect((button('작업 시작') as HTMLButtonElement).disabled).toBe(true)
  await user.click(button('취소'))
  expect(api.install).not.toHaveBeenCalled()
})
it('sends only explicitly confirmed update IDs and offers retry', async () => {
  const q: Queue = {
    done: 1,
    log: [],
    jobs: [{ id: 'Bandisoft.Bandizip', phase: 'failed', message: '조회 오류', version, reboot: false }],
    mode: 'updates',
    stopping: false,
  }
  vi.mocked(api.install).mockResolvedValue(q)
  const user = await open()
  await user.click(button('전체 버전 확인'))
  await user.click(await screen.findByRole('button', { name: /모두 업데이트/ }))
  expect(api.install).not.toHaveBeenCalled()
  await user.click(within(screen.getByRole('dialog')).getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledWith(['Bandisoft.Bandizip'], 'updates', false)
  await user.click(await screen.findByRole('button', { name: /실패 1개 재시도/ }))
  expect(api.install).toHaveBeenCalledTimes(1)
  expect(screen.getByRole('dialog').textContent).toContain('1개 앱 업데이트 확인')
})
it('redetection resets the memo and a stale message cannot be copied', async () => {
  vi.mocked(api.card).mockRejectedValue('식별자를 지워 주세요.')
  const user = await open()
  await user.click(button('출고 카드'))
  await user.click(button('내 PC 감지'))
  await screen.findByText('60 Hz')
  await user.click(button('부품별 사양'))
  expect(within(screen.getByRole('article')).getByText('테스트 CPU')).toBeTruthy()
  await user.click(button('출고 카드 보기'))
  fireEvent.change(screen.getByRole('textbox', { name: /세팅 메모/ }), { target: { value: '홍길동' } })
  await screen.findByText('식별자를 지워 주세요.')
  expect((button('텍스트 복사') as HTMLButtonElement).disabled).toBe(true)
  await user.click(button('사양 · 자동 검수'))
  vi.mocked(api.detect).mockResolvedValue({ ...inspection, generation: 2 })
  await user.click(button('다시 감지'))
  await user.click(button('출고 카드 보기'))
  expect((screen.getByRole('textbox', { name: /세팅 메모/ }) as HTMLTextAreaElement).value).toBe('')
  expect(api.copy).not.toHaveBeenCalled()
})
it('offers only the four common presets after a discrete GPU was detected', async () => {
  const common: Preset[] = [
    setting,
    { ...setting, id: 'suggestions', title: '시작 메뉴 추천·광고 끄기' },
    { ...setting, id: 'widgets', title: '작업표시줄 위젯 숨기기' },
    { ...setting, id: 'search', title: '작업표시줄 검색을 아이콘으로 축소' },
  ]
  vi.mocked(api.presets).mockResolvedValue(common)
  vi.mocked(api.startup).mockResolvedValue({
    ...initial,
    inspection: {
      ...inspection,
      report: {
        ...inspection.report,
        parts: [
          ...inspection.report.parts,
          {
            title: 'GPU',
            kind: 'gpu',
            integrated: false,
            kindSource: 'DXCore',
            note: null,
            facts: [{ label: '모델명', value: 'NVIDIA GeForce RTX 4080', source: 'DXGI', bytes: null }],
          },
        ],
      },
    },
  })
  const user = await open()
  await user.click(button('안전 마무리'))
  await screen.findByText('작업표시줄 위젯 숨기기')
  expect(screen.queryByText(/HAGS|게임 모드|포인터 정확도|마우스 가속/)).toBeNull()
  await user.click(button('선택 항목 적용'))
  expect(api.preview).toHaveBeenCalledWith(['extensions', 'suggestions', 'widgets', 'search'], true)
  await user.click(button('취소'))
  expect(api.apply).not.toHaveBeenCalled()
})

it('finish preview, cancel and empty restore do not write', async () => {
  const user = await open()
  await user.click(button('안전 마무리'))
  await screen.findByText('HideFileExt')
  await user.click(button('선택 항목 적용'))
  expect(api.preview).toHaveBeenCalledWith(['extensions'], true)
  await user.click(button('취소'))
  expect(api.discard).toHaveBeenCalledWith(7)
  await user.click(button('백업 복원'))
  expect((button('복원 미리보기') as HTMLButtonElement).disabled).toBe(true)
  expect(api.apply).not.toHaveBeenCalled()
})
it('shows packaged notices without online activity', async () => {
  const user = await open()
  await user.click(button('다하고래 정보 및 라이선스'))
  await user.click(await screen.findByText('오픈소스 및 글꼴 라이선스'))
  const list = screen.getByLabelText('구성 요소') as HTMLSelectElement
  expect(list.selectedOptions[0].textContent).toContain('pretendard')
  expect(screen.getByRole('dialog').textContent).toContain('SIL OPEN FONT LICENSE')
  expect(api.scan).not.toHaveBeenCalled()
  await user.click(button('확인'))
  expect(screen.queryByRole('dialog')).toBeNull()
})

it('persists only the chosen appearance', async () => {
  const user = await open()
  await user.click(button('다크 모드'))
  await waitFor(() => expect(document.documentElement.dataset.theme).toBe('dark'))
  expect(localStorage.getItem('theme')).toBe('dark')
  expect(localStorage.length).toBe(1)
})

it('shows local registrations needing attention and uses the registered package in review', async () => {
  vi.mocked(api.startup).mockResolvedValue({
    ...initial,
    toolsReady: true,
    availability: [
      { ...version, id: 'Kakao.KakaoTalk', package: 'Kakao.KakaoTalk' },
      { ...version, state: 'unknown', note: '설치 정보 불일치로 중복 설치를 생략합니다.' },
    ],
  })
  const user = await open()
  expect(button('포터블 폴더 열기')).toBeTruthy()
  await user.click(button('확인 필요 1개'))
  expect(await screen.findByText(/중복 설치를 생략합니다/)).toBeTruthy()
  expect(screen.queryByRole('checkbox', { name: '카카오톡' })).toBeNull()
  await user.click(button('모두 업데이트'))
  const review = screen.getByRole('dialog')
  expect(review.textContent).toContain('Kakao.KakaoTalk')
  expect(review.textContent).not.toContain('반디집')
  expect(api.install).not.toHaveBeenCalled()
})

it('an update-only batch keeps unrelated selections and reports a restart', async () => {
  vi.mocked(api.startup).mockResolvedValue({ ...initial, availability: [version] })
  vi.mocked(api.install).mockResolvedValue({
    mode: 'updates',
    stopping: false,
    done: 1,
    log: [],
    jobs: [
      {
        id: version.id,
        phase: 'succeeded',
        message: '업데이트 완료',
        version: { ...version, installed: '2', state: 'current' },
        reboot: true,
      },
    ],
  })
  const user = await open()
  await user.click(screen.getByRole('checkbox', { name: '카카오톡' }))
  await user.click(button('모두 업데이트'))
  await user.click(within(screen.getByRole('dialog')).getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(await screen.findByText(/설치를 마치려면 Windows/)).toBeTruthy()
  expect(api.install).toHaveBeenCalledWith(['Bandisoft.Bandizip'], 'updates', false)
  expect(screen.getByRole('checkbox', { name: '카카오톡' }).getAttribute('aria-checked')).toBe('true')
})

it('never copies the previous card while checking an edited memo', async () => {
  vi.mocked(api.startup).mockResolvedValue({ ...initial, inspection })
  vi.mocked(api.card)
    .mockResolvedValueOnce({ lines: [], attention: [], summary: [], memo: null })
    .mockRejectedValue('식별자 확인 필요')
  vi.mocked(api.copy).mockResolvedValue(undefined)
  const user = await open()
  await user.click(button('출고 카드'))
  const first = await screen.findByAltText('PC 출고 카드 미리보기')
  await user.click(button('이미지 복사 (PNG)'))
  expect(api.copy).toHaveBeenCalledWith(inspection.generation, '', { format: 'png', image: 'ZmFrZQ==' })
  await user.click(button('텍스트 복사'))
  expect(api.copy).toHaveBeenLastCalledWith(inspection.generation, '', { format: 'text' })
  fireEvent.change(screen.getByRole('textbox', { name: /세팅 메모/ }), {
    target: { value: 'PC 이름 EXAMPLE' },
  })
  expect(first.isConnected).toBe(true)
  expect(first.getAttribute('aria-hidden')).toBe('true')
  expect((button('이미지 복사 (PNG)') as HTMLButtonElement).disabled).toBe(true)
  expect((button('텍스트 복사') as HTMLButtonElement).disabled).toBe(true)
  await screen.findByText('식별자 확인 필요')
  expect(first.isConnected).toBe(false)
  expect(api.copy).toHaveBeenCalledTimes(2)
})

it('only a valid backup can be previewed and the commit sends its ticket', async () => {
  const source = {
    valid: true,
    id: '0/backup_20261217_123455.json',
    location: '실행 폴더',
    name: 'backup_20261217_123455.json',
  }
  vi.mocked(api.backups).mockResolvedValue([
    { ...source, valid: false, id: 'bad', name: 'bad.json' },
    source,
  ])
  const current = setting.values[0].target
  const previous = setting.values[0].current
  vi.mocked(api.restore).mockResolvedValue({
    ticket: 17,
    point: true,
    restore: true,
    rows: [{ name: 'HideFileExt', path: 'HKCU', kind: 'REG_DWORD', before: current, after: previous }],
  })
  vi.mocked(api.apply).mockResolvedValue({
    success: true,
    message: '복원 완료',
    backup: '새 백업',
    restorePoint: '생성됨',
    recoveryNeeded: false,
    rows: [
      {
        change: { Id: 'HideFileExt', Before: current, After: previous },
        path: 'HKCU',
        kind: 'REG_DWORD',
        status: '확인됨',
        actual: previous,
      },
    ],
  })
  const user = await open()
  await user.click(button('안전 마무리'))
  await screen.findByText('HideFileExt')
  await user.click(button('백업 복원'))
  expect((screen.getByRole('radio', { name: /bad.json/ }) as HTMLInputElement).disabled).toBe(true)
  await user.click(button('복원 미리보기'))
  expect(api.restore).toHaveBeenCalledWith(source.id, true)
  expect(api.apply).not.toHaveBeenCalled()
  await user.click(button('백업 복원 적용'))
  expect(api.apply).toHaveBeenCalledWith(17)
  expect(api.apply).toHaveBeenCalledTimes(1)
  expect(await screen.findByText('복원 완료')).toBeTruthy()
  expect(screen.getByRole('table').textContent).toContain('확인됨')
  expect(api.presets).toHaveBeenCalledTimes(2)
})

const tile = (name: string) => screen.getByRole('checkbox', { name })
const selected = (name: string) => tile(name).getAttribute('aria-checked') === 'true'
const disabled = (el: HTMLElement) => (el as HTMLButtonElement).disabled
const dialog = () => within(screen.getByRole('dialog'))

const essentials = [
  ['Bandisoft.Bandizip', '반디집'],
  ['Kakao.KakaoTalk', '카카오톡'],
  ['Bandisoft.BandiView', '반디뷰'],
  ['NAVER.Whale', '네이버 웨일'],
  ['Discord.Discord', 'Discord'],
  ['Valve.Steam', 'Steam'],
]
const diagnostics = [
  ['CPUID.CPU-Z', 'CPU-Z'],
  ['TechPowerUp.GPU-Z', 'GPU-Z'],
  ['REALiX.HWiNFO', 'HWiNFO'],
  ['CrystalDewWorld.CrystalDiskInfo', 'CrystalDiskInfo'],
  ['CrystalDewWorld.CrystalDiskMark', 'CrystalDiskMark'],
]
function withTwoPacks(availability: Availability[] = []) {
  const apps = [
    ...essentials.map(([id, name]) => ({ ...catalog[1], id, name, packs: ['기본'] })),
    ...diagnostics.map(([id, name]) => ({ ...catalog[1], id, name, packs: ['점검'] })),
    { ...catalog[1], id: 'Git.Git', name: 'Git', packs: [], excludeFromSelectAll: true },
    ...catalog.slice(2),
  ]
  vi.mocked(api.startup).mockResolvedValue({ ...initial, catalog: apps, availability })
  return open()
}

it('shows exactly two presets, the six essentials first and only their IDs in the confirmed queue', async () => {
  const user = await withTwoPacks()
  const quick = within(screen.getByRole('region', { name: '빠른 선택' }))
  expect(quick.getAllByRole('button')).toHaveLength(2)
  expect(quick.getByRole('button', { name: /기본 필수/ }).textContent).toContain('6개')
  expect(quick.getByRole('button', { name: /PC 점검/ }).textContent).toContain('5개')
  expect(
    screen
      .getAllByRole('checkbox')
      .slice(0, 6)
      .map((tile) => tile.getAttribute('aria-label')),
  ).toEqual(essentials.map(([, name]) => name))
  const ids = essentials.map(([id]) => id)
  vi.mocked(api.install).mockResolvedValue({
    mode: 'ensure',
    stopping: false,
    done: ids.length,
    log: [],
    jobs: ids.map((id) => ({ id, phase: 'succeeded', message: '완료', version: null, reboot: false })),
  })
  await user.click(button(/전문가 도구/))
  await user.click(button(/기본 필수/))
  expect(essentials.every(([, name]) => selected(name))).toBe(true)
  expect(
    ['Git', '이음오피스', 'Process Explorer', 'Autoruns', 'OBS Studio', '외부 앱'].some(selected),
  ).toBe(false)
  expect(button(/개 선택/).textContent).toContain('6개 선택')
  await user.click(button('선택 설치·업데이트'))
  expect(dialog().getByRole('heading').textContent).toContain('6개 앱')
  expect(dialog().getAllByText('WinGet · NAVER.Whale')).toHaveLength(1)
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith(ids, 'ensure', false)
  expect(button(/기본 필수/).getAttribute('aria-pressed')).toBe('false')
  expect(disabled(button('선택 설치·업데이트'))).toBe(true)
})

it('toggles only the five diagnostic tools and preserves independent choices', async () => {
  const user = await withTwoPacks()
  const basic = button(/기본 필수/)
  const check = button(/PC 점검/)
  await user.click(tile('Git'))
  await user.click(basic)
  await user.click(check)
  await user.click(basic)
  expect(diagnostics.every(([, name]) => selected(name))).toBe(true)
  expect(essentials.some(([, name]) => selected(name))).toBe(false)
  expect(selected('Git')).toBe(true)
  await user.click(check)
  expect(screen.getAllByRole('checkbox', { checked: true })).toEqual([tile('Git')])
  await user.click(button('선택 해제'))
  await user.click(button(/전문가 도구/))
  await user.click(button('전체 선택'))
  expect(screen.getAllByRole('checkbox', { checked: true })).toHaveLength(11)
  expect(
    ['Git', '이음오피스', 'Process Explorer', 'Autoruns', 'OBS Studio', '외부 앱'].some(selected),
  ).toBe(false)
  expect(api.install).not.toHaveBeenCalled()
})

it('keeps direct choices, detaches incomplete packs and clears hidden selections', async () => {
  const user = await withTwoPacks()
  const basic = button(/기본 필수/)
  const check = button(/PC 점검/)
  await user.click(tile('반디집'))
  await user.click(basic)
  expect(basic.textContent).toContain('5개')
  await user.click(basic)
  expect(selected('반디집')).toBe(true)
  expect(selected('카카오톡')).toBe(false)
  await user.click(basic)
  await user.click(check)
  await user.click(tile('반디집'))
  expect([basic, check].map((el) => el.getAttribute('aria-pressed'))).toEqual(['false', 'true'])
  expect(['카카오톡', '네이버 웨일', 'Discord', 'Steam'].every(selected)).toBe(true)
  await user.click(tile('반디집'))
  expect(basic.getAttribute('aria-pressed')).toBe('false')
  await user.click(tile('이음오피스'))
  await user.click(button(/전문가 도구/))
  await user.click(tile('OBS Studio'))
  await user.click(button(/전문가 도구/))
  await user.type(screen.getByLabelText('앱 검색'), 'Steam')
  await user.click(button('선택 해제'))
  await user.click(button('검색어 지우기'))
  await user.click(button(/전문가 도구/))
  expect(screen.queryAllByRole('checkbox', { checked: true })).toHaveLength(0)
  expect(basic.textContent).toContain('6개')
  expect(check.textContent).toContain('5개')
  expect(disabled(button('선택 설치·업데이트'))).toBe(true)
  expect(api.install).not.toHaveBeenCalled()
})

it('shows the local Whale version on lookup failure and only opens the official fallback on demand', async () => {
  const user = await withTwoPacks([
    { ...version, id: 'NAVER.Whale', state: 'unknown', installed: '5.41.429.7', latest: null },
  ])
  expect(tile('네이버 웨일').textContent).toContain('확인 필요')
  expect(tile('네이버 웨일').textContent).toContain('5.41.429.7')
  expect(api.tool).not.toHaveBeenCalled()
  await user.click(button('웨일 공식 다운로드'))
  expect(api.tool).toHaveBeenCalledExactlyOnceWith('whale')
  expect(selected('네이버 웨일')).toBe(false)
  await user.click(tile('네이버 웨일'))
  await user.tab()
  expect(document.activeElement).toBe(button('네이버 웨일 공식 다운로드'))
  await user.keyboard('{Enter}')
  expect(api.tool).toHaveBeenCalledTimes(2)
  expect(selected('네이버 웨일')).toBe(true)
  expect(api.install).not.toHaveBeenCalled()
})

it('routes Whale updates through WinGet and offers the official site after failure', async () => {
  const whale = { ...version, id: 'NAVER.Whale', installed: '5.41.429.7', latest: '5.41.429.8' }
  const user = await withTwoPacks([whale])
  vi.mocked(api.install).mockResolvedValue({
    done: 1,
    log: [],
    mode: 'updates',
    stopping: false,
    jobs: [{ id: whale.id, phase: 'failed', message: 'WinGet 실패', version: whale, reboot: false }],
  })
  expect(tile('네이버 웨일').textContent).toContain('5.41.429.8')
  await user.click(button('업데이트만 선택'))
  await user.click(button('선택 업데이트'))
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith([whale.id], 'updates', false)
  expect(api.tool).not.toHaveBeenCalled()
  await user.click(dialog().getByRole('button', { name: '웨일 공식 다운로드' }))
  expect(api.tool).toHaveBeenCalledExactlyOnceWith('whale')
  expect(api.install).toHaveBeenCalledTimes(1)
})

it('opens only the requested Bandisoft page from each card without selecting or running an app', async () => {
  const user = await withTwoPacks()
  for (const [name, tool] of [
    ['반디뷰', 'bandiView'],
    ['반디집', 'bandizip'],
  ]) {
    const download = button(name + ' 공식 다운로드')
    expect(download.title).toContain('kr.bandisoft.com')
    await user.click(download)
    expect(api.tool).toHaveBeenLastCalledWith(tool)
    expect(selected(name)).toBe(false)
  }
  expect(api.install).not.toHaveBeenCalled()
})

it('keeps WinGet details and manual recovery in both history views after the next app succeeds', async () => {
  const view: Availability = {
    ...version,
    id: 'Bandisoft.BandiView',
    state: 'missing',
    installed: null,
    latest: '8.06',
  }
  const zip: Availability = {
    ...version,
    id: 'Bandisoft.Bandizip',
    state: 'current',
    installed: '8.02',
    latest: '8.02',
  }
  const user = await withTwoPacks([view])
  const failed = {
    id: view.id,
    phase: 'failed' as const,
    manualDownload: true,
    message:
      'WinGet 설치 실패 · 종료 코드 0x8A150011 (-1978335215)\n설치 파일의 SHA-256이 WinGet 목록과 달라 실행을 차단했습니다.\nstdout · Installer hash does not match.\n공식 설치 파일 검증 실패 · Windows 디지털 서명 확인 실패',
  }
  const succeeded = { id: zip.id, phase: 'succeeded' as const, message: '설치 버전 확인 완료' }
  vi.mocked(api.install).mockResolvedValueOnce({
    done: 2,
    stopping: false,
    mode: 'ensure',
    log: [failed, succeeded],
    jobs: [
      { ...failed, version: view, reboot: false },
      { ...succeeded, version: zip, reboot: false },
    ],
  })
  await user.click(tile('반디뷰'))
  await user.click(tile('반디집'))
  await user.click(button('선택 설치·업데이트'))
  expect(screen.getByRole('dialog').textContent).toContain('WinGet 해시가 일치하지 않을 때만')
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith([view.id, zip.id], 'ensure', false)
  expect(api.tool).not.toHaveBeenCalled()
  for (const tab of ['앱별 상태', '작업 로그']) {
    await user.click(dialog().getByRole('button', { name: tab }))
    const body = screen.getByRole('dialog').textContent
    expect(body).toContain('종료 코드 0x8A150011 (-1978335215)')
    expect(body).toContain('SHA-256')
    expect(body).toContain('stdout · Installer hash does not match.')
    expect(body).toContain('Windows 디지털 서명 확인 실패')
    expect(body).toContain('설치 버전 확인 완료')
    expect(dialog().queryByRole('button', { name: '반디집 공식 다운로드' })).toBeNull()
    await user.click(dialog().getByRole('button', { name: '반디뷰 공식 다운로드' }))
    expect(api.tool).toHaveBeenLastCalledWith('bandiView')
  }
  await user.click(dialog().getByText('닫기'))
  expect(tile('반디뷰').textContent).toContain('미설치')
  expect(selected('반디뷰')).toBe(true)
  expect(selected('반디집')).toBe(false)
  await user.click(button('작업 내역'))
  expect(screen.getByRole('dialog').textContent).toContain('0x8A150011')
  await user.click(dialog().getByRole('button', { name: '실패 1개 재시도' }))
  expect(dialog().getByText('반디뷰')).toBeTruthy()
  expect(dialog().queryByText('반디집')).toBeNull()
  expect(api.install).toHaveBeenCalledTimes(1)
})

it('records signed recovery without a second app confirmation or a manual link for unrelated failures', async () => {
  const view = { id: 'Bandisoft.BandiView', phase: 'succeeded' as const, message: '설치 버전 확인 완료' }
  const zip = {
    id: 'Bandisoft.Bandizip',
    phase: 'failed' as const,
    message: '종료 코드 0x800704C7 · 관리자 승인 취소',
  }
  const user = await withTwoPacks()
  vi.mocked(api.install).mockResolvedValueOnce({
    done: 2,
    stopping: false,
    mode: 'ensure',
    log: [
      {
        id: view.id,
        phase: 'installing',
        message: 'WinGet 해시 불일치 → 공식 서명 검증 설치로 전환\n종료 코드 0x8A150011',
      },
      {
        id: view.id,
        phase: 'installing',
        message: '반디소프트 서명 확인 완료 · BandiView 8.06 공식 설치 실행 중',
      },
      view,
      zip,
    ],
    jobs: [
      {
        ...view,
        version: { ...version, id: view.id, installed: '8.06', latest: '8.06', state: 'current' },
        reboot: false,
      },
      { ...zip, version: null, reboot: false },
    ],
  })
  await user.click(tile('반디뷰'))
  await user.click(tile('반디집'))
  await user.click(button('선택 설치·업데이트'))
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith([view.id, zip.id], 'ensure', false)
  expect(dialog().queryByRole('button', { name: /공식 다운로드/ })).toBeNull()
  await user.click(dialog().getByRole('button', { name: '작업 로그' }))
  expect(dialog().getByText(/WinGet 해시 불일치 → 공식 서명 검증 설치로 전환/)).toBeTruthy()
  expect(dialog().getByText(/반디소프트 서명 확인 완료/)).toBeTruthy()
  expect(dialog().getByText(/관리자 승인 취소/)).toBeTruthy()
  expect(dialog().queryByRole('button', { name: /공식 다운로드/ })).toBeNull()
  expect(api.tool).not.toHaveBeenCalled()
})

it('keeps the office checkbox and site independently keyboard operable', async () => {
  const user = await open()
  const office = tile('이음오피스')
  office.focus()
  await user.keyboard(' ')
  expect(selected('이음오피스')).toBe(true)
  expect(api.tool).not.toHaveBeenCalled()
  await user.tab()
  expect(document.activeElement).toBe(button('공식 사이트'))
  await user.keyboard('{Enter}')
  expect(api.tool).toHaveBeenCalledExactlyOnceWith('ieumOffice')
  expect(selected('이음오피스')).toBe(true)
  await user.tab({ shift: true })
  await user.keyboard(' ')
  expect(selected('이음오피스')).toBe(false)
  expect(api.install).not.toHaveBeenCalled()
})

it('keeps validated memo content in both exports without copying editor controls', async () => {
  const memo = '메모리 안정화 테스트 완료\n저소음 설정 적용'
  const data = { lines: [], summary: [], attention: [], memo }
  vi.mocked(api.startup).mockResolvedValue({ ...initial, inspection })
  vi.mocked(api.card).mockImplementation(async (_, value) => ({ ...data, memo: value || null }))
  const user = await open()
  await user.click(button('출고 카드'))
  await screen.findByAltText('PC 출고 카드 미리보기')
  fireEvent.change(screen.getByRole('textbox', { name: /세팅 메모/ }), { target: { value: memo } })
  await waitFor(() => expect(drawCard).toHaveBeenLastCalledWith(data))
  await user.click(button('이미지 복사 (PNG)'))
  expect(api.copy).toHaveBeenLastCalledWith(inspection.generation, memo, {
    format: 'png',
    image: 'ZmFrZQ==',
  })
  await user.click(button('텍스트 복사'))
  expect(api.copy).toHaveBeenLastCalledWith(inspection.generation, memo, { format: 'text' })
})

it('has compact general rows, an opt-in office section, and a closed expert accordion', async () => {
  const user = await open()
  const expert = button(/전문가 도구/)
  expect(expert.getAttribute('aria-expanded')).toBe('false')
  expect(screen.queryByRole('checkbox', { name: 'Process Explorer' })).toBeNull()
  expect(screen.queryByRole('checkbox', { name: 'Autoruns' })).toBeNull()
  expect(screen.queryByRole('checkbox', { name: 'OBS Studio' })).toBeNull()
  expect(screen.getByRole('region', { name: '선택 · 문서/오피스' })).toBeTruthy()
  await user.click(button('전체 선택'))
  expect(selected('반디집') && selected('카카오톡')).toBe(true)
  expect(selected('이음오피스')).toBe(false)
  expect(selected('외부 앱')).toBe(false)
  await user.click(expert)
  expect(selected('Process Explorer') || selected('Autoruns')).toBe(false)
  await user.click(tile('Process Explorer'))
  await user.click(expert)
  expect(expert.textContent).toContain('선택 1개')
  await user.click(button('선택 설치·업데이트'))
  expect(dialog().getByText('Process Explorer')).toBeTruthy()
  expect(dialog().queryByText('Autoruns')).toBeNull()
  expect(dialog().getByText(/3개 앱/)).toBeTruthy()
  await user.click(button('취소'))
  await user.click(expert)
  expect(selected('Process Explorer')).toBe(true)
  await user.click(button('전체 선택'))
  expect(selected('Autoruns')).toBe(false)
  expect(selected('OBS Studio')).toBe(false)
  await user.click(expert)
  await user.click(button('선택 해제'))
  await user.click(expert)
  expect(selected('Process Explorer') || selected('Autoruns')).toBe(false)
  expect(disabled(button('선택 설치·업데이트'))).toBe(true)
  expect(api.install).not.toHaveBeenCalled()
})

it('keeps OBS only in the expert section and out of select all, while allowing manual install and update', async () => {
  const obs = { ...version, id: 'OBSProject.OBSStudio' }
  vi.mocked(api.scan).mockResolvedValue([obs])
  const user = await open()
  await user.click(button('전체 선택'))
  await user.click(button(/전문가 도구/))
  expect(screen.getAllByRole('checkbox', { name: 'OBS Studio' })).toHaveLength(1)
  expect(tile('OBS Studio').closest('#expert-list')).toBeTruthy()
  expect(selected('OBS Studio')).toBe(false)
  await user.click(button('전체 선택'))
  expect(selected('OBS Studio')).toBe(false)
  await user.click(button('선택 해제'))
  await user.click(tile('OBS Studio'))
  await user.click(button('선택 설치·업데이트'))
  expect(dialog().getByText('WinGet · OBSProject.OBSStudio')).toBeTruthy()
  await user.click(button('취소'))
  await user.click(button('선택 해제'))
  await user.click(button('전체 버전 확인'))
  expect(api.scan).toHaveBeenCalledWith(expect.arrayContaining([obs.id]))
  await user.click(button('업데이트만 선택'))
  expect(selected('OBS Studio')).toBe(true)
  await user.click(button('선택 업데이트'))
  expect(dialog().getByText('OBS Studio')).toBeTruthy()
  expect(api.install).not.toHaveBeenCalled()
  vi.mocked(api.install).mockResolvedValue({
    done: 1,
    mode: 'updates',
    stopping: false,
    log: [],
    jobs: [
      {
        id: obs.id,
        phase: 'succeeded',
        message: '설치 버전 확인 완료',
        reboot: false,
        version: { ...obs, state: 'current', installed: obs.latest },
      },
    ],
  })
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledWith([obs.id], 'updates', false)
  expect(tile('OBS Studio').textContent).toContain('최신')
})

it('search finds an expert tool and keeps its check after folding, filtering and switching tabs', async () => {
  const user = await open()
  const search = screen.getByLabelText('앱 검색')
  await user.type(search, 'process explorer')
  await user.click(tile('Process Explorer'))
  await user.clear(search)
  await user.click(button(/전문가 도구/))
  await user.click(button('사양 · 자동 검수'))
  await user.click(button('유틸리티 센터'))
  await user.click(button(/개 선택/))
  expect(selected('Process Explorer')).toBe(true)
  expect(screen.queryByRole('checkbox', { name: '카카오톡' })).toBeNull()
})

it('filters only checked missing/update states and runs an update-only selection without installing missing apps', async () => {
  vi.mocked(api.startup).mockResolvedValue({
    ...initial,
    availability: [
      version,
      { ...version, id: 'Kakao.KakaoTalk', state: 'missing', installed: null },
      { ...version, id: 'ieumoffice', state: 'update' },
      { ...version, id: 'Example.Viewer', state: 'unknown' },
      { ...version, id: 'procexp', state: 'update' },
      { ...version, id: 'autoruns', state: 'current' },
    ],
  })
  vi.mocked(api.install).mockResolvedValue({
    jobs: [{ id: version.id, phase: 'skipped', message: '미설치', version, reboot: false }],
    done: 1,
    stopping: false,
    mode: 'updates',
    log: [],
  })
  const user = await open()
  await user.click(button('미설치 · 업데이트만'))
  expect(tile('반디집')).toBeTruthy()
  expect(tile('카카오톡')).toBeTruthy()
  expect(tile('이음오피스')).toBeTruthy()
  expect(screen.queryByRole('checkbox', { name: '외부 앱' })).toBeNull()
  await user.click(button('전체 선택'))
  await user.click(button('업데이트만 선택'))
  expect(selected('반디집')).toBe(true)
  expect(selected('카카오톡') || selected('이음오피스')).toBe(false)
  await user.click(button('선택 업데이트'))
  expect(screen.getByRole('dialog').textContent).toContain('1개 앱 업데이트 확인')
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledWith(['Bandisoft.Bandizip'], 'updates', false)
})

it('does not treat unscanned, current, installed or unavailable as actionable', async () => {
  const user = await open()
  await user.click(button('미설치 · 업데이트만'))
  expect(screen.queryAllByRole('checkbox')).toHaveLength(0)
  expect(api.scan).not.toHaveBeenCalled()
  expect(disabled(button('전체 선택'))).toBe(true)
  expect(disabled(button('업데이트만 선택'))).toBe(true)
  await user.click(button('전체'))
  expect(tile('카카오톡')).toBeTruthy()
  for (const state of ['current', 'installed', 'unavailable', 'unknown'] as const) {
    expect(
      filterApps(catalog, '', '', 'actionable', [], { [version.id]: { ...version, state } }),
    ).toHaveLength(0)
  }
})

it('shows the pinned office target after a scan without advertising it as latest or including it in bulk upgrades', async () => {
  vi.mocked(api.startup).mockResolvedValue({
    ...initial,
    availability: [
      { ...version, id: 'ieumoffice', installed: '0.14.1', latest: null },
      { ...version, id: 'procexp' },
      { ...version, id: 'Example.Viewer' },
    ],
  })
  const user = await open()
  expect(tile('이음오피스').textContent).toContain('0.14.1')
  expect(tile('이음오피스').textContent).toContain('지정 0.14.2')
  expect(tile('이음오피스').textContent).not.toContain('최신')
  expect(screen.queryByRole('button', { name: '모두 업데이트' })).toBeNull()
  await user.click(button(/전문가 도구/))
  await user.click(button('모두 업데이트'))
  expect(dialog().getByText('Process Explorer')).toBeTruthy()
  expect(dialog().queryByText('이음오피스')).toBeNull()
  expect(dialog().queryByText('외부 앱')).toBeNull()
  expect(api.install).not.toHaveBeenCalled()
})

it('distinguishes a missing IeumOffice, a failed query and a verified version on successive scans', async () => {
  const user = await open()
  for (const [state, installed, label] of [
    ['missing', null, '미설치'],
    ['installed', '0.14.2', '설치됨'],
    ['unknown', null, '확인 필요'],
  ] as const) {
    vi.mocked(api.scan).mockResolvedValueOnce([
      { id: 'ieumoffice', state, installed, latest: null, note: label },
    ])
    await user.click(button('전체 버전 확인'))
    await waitFor(() => expect(tile('이음오피스').querySelector('.state')?.textContent).toBe(label))
    expect(selected('이음오피스')).toBe(false)
    if (!installed) expect(tile('이음오피스').textContent).not.toContain('설치됨')
  }
  expect(api.install).not.toHaveBeenCalled()
})

it('requires a separate unsigned-installer acknowledgement, shows the filename, and passes only selected IDs', async () => {
  vi.mocked(api.install).mockResolvedValue({
    done: 1,
    mode: 'ensure',
    stopping: false,
    log: [],
    jobs: [
      {
        id: 'ieumoffice',
        phase: 'unconfirmed',
        message: '등록 정보 미확인',
        version: {
          id: 'ieumoffice',
          state: 'unknown',
          installed: null,
          latest: null,
          note: '설치 정보 미확인',
        },
        reboot: false,
      },
    ],
  })
  const user = await open()
  await user.click(button('공식 사이트'))
  expect(api.tool).toHaveBeenCalledWith('ieumOffice')
  await user.click(tile('이음오피스'))
  await user.click(button('선택 설치·업데이트'))
  expect(screen.getByRole('dialog').textContent).toContain('IeumOffice-Setup-0.14.2.exe')
  expect(screen.getByRole('dialog').textContent).not.toContain('포터블')
  await user.click(dialog().getByRole('checkbox', { name: /사용 조건/ }))
  expect(disabled(button('작업 시작'))).toBe(true)
  await user.click(button('취소'))
  expect(api.install).not.toHaveBeenCalled()
  await user.click(button('선택 설치·업데이트'))
  await user.click(dialog().getByRole('checkbox', { name: /코드 서명/ }))
  expect(disabled(button('작업 시작'))).toBe(true)
  await user.click(dialog().getByRole('checkbox', { name: /사용 조건/ }))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledWith(['ieumoffice'], 'ensure', true)
  expect(tile('이음오피스').textContent).toContain('확인 필요')
  expect(tile('이음오피스').textContent).not.toContain('설치됨')
  expect(screen.queryByRole('button', { name: '포터블 폴더 열기' })).toBeNull()
})

it('shows the external WinGet identity at confirmation and errors without blocking built-in apps', async () => {
  vi.mocked(api.startup).mockResolvedValue({ ...initial, catalogWarning: '추가 목록 오류' })
  const user = await open()
  expect(screen.getByRole('alert').textContent).toContain('catalog.custom.json')
  await user.click(tile('외부 앱'))
  await user.click(button('선택 설치·업데이트'))
  expect(screen.getByRole('dialog').textContent).toContain('WinGet · Example.Viewer · 사용자 추가')
  expect(api.install).not.toHaveBeenCalled()
})

const manual3060: Inspection['drivers'][number] = {
  ...inspection.drivers[0],
  model: 'NVIDIA GeForce RTX 3060',
  family: 'GeForce RTX 30 Series',
  windows: 'Windows 11 Pro · 빌드 26300',
  selection: 'GeForce RTX 30 Series | GeForce RTX 3060 | Windows 11',
}
const verified3060: Inspection['drivers'][number] = {
  ...manual3060,
  links: [
    {
      vendor: 'NVIDIA',
      manual: false,
      url: 'https://www.nvidia.com/ko-kr/drivers/details/100001/',
      release: { channel: 'gameReady', version: '610.12' },
    },
    {
      vendor: 'NVIDIA',
      manual: false,
      url: 'https://www.nvidia.com/ko-kr/drivers/details/100002/',
      release: { channel: 'studio', version: '610.12' },
    },
    ...manual3060.links,
  ],
}
const arcGuide: Inspection['drivers'][number] = {
  model: 'Intel(R) Arc(TM) A770 Graphics',
  family: 'Intel Arc · Windows',
  windows: 'Windows 11 Pro · 빌드 26100',
  links: [
    {
      vendor: 'Intel',
      manual: false,
      url: 'https://www.intel.co.kr/content/www/kr/ko/download/785597/intel-arc-iris-xe-graphics-windows.html',
    },
    initial.driverFallback.links[2],
  ],
}

const amdAuto = initial.driverFallback.links[1]
const radeonBase = 'https://www.amd.com/ko/support/downloads/drivers.html/graphics/radeon-rx'
const apu: Inspection['drivers'][number] = {
  model: 'AMD Radeon 780M Graphics',
  family: null,
  windows: 'Windows 11 Pro · 빌드 26100',
  links: [amdAuto],
}

it.each([
  ['AMD Radeon RX 9070 XT', '9000', '/amd-radeon-rx-9070-xt.html'],
  ['AMD Radeon RX 6750 GRE', '6000', '.html'],
])(
  'offers the official Radeon page and AMD Auto-Detect per adapter for %s',
  async (model, series, path) => {
    const url = `${radeonBase}/radeon-rx-${series}-series${path}`
    const gpu: Inspection['drivers'][number] = {
      model,
      family: `Radeon RX ${series} 시리즈`,
      windows: apu.windows,
      links: [{ vendor: 'AMD', manual: false, url }, amdAuto],
    }
    vi.mocked(api.lookupDrivers).mockResolvedValueOnce({ generation: 51, drivers: [gpu, apu] })
    const user = await open()
    await user.click(button('GPU 드라이버'))
    expect(api.driver).not.toHaveBeenCalled()
    const headings = dialog().getAllByRole('heading', { level: 3 })
    expect(headings[0].textContent).toContain(model)
    expect(headings[1].textContent).toContain(apu.model)
    const official = button('공식 드라이버 페이지 열기')
    expect(official.getAttribute('title')).toBe(url)
    await user.click(official)
    expect(api.driver).toHaveBeenCalledExactlyOnceWith(51, 0, 0)
    const auto = dialog().getAllByRole('button', { name: 'AMD 자동 감지·통합 페이지' })
    expect(auto).toHaveLength(2)
    for (const [adapter, target] of auto.entries()) {
      expect(target.getAttribute('title')).toBe(amdAuto.url)
      await user.click(target)
      expect(api.driver).toHaveBeenLastCalledWith(51, adapter, adapter === 0 ? 1 : 0)
    }
    expect(api.install).not.toHaveBeenCalled()
    expect(api.scan).not.toHaveBeenCalled()
  },
)

it('shows only one AMD Auto-Detect link on an APU, without automatically launching it', async () => {
  vi.mocked(api.lookupDrivers).mockResolvedValueOnce({ generation: 52, drivers: [apu] })
  const user = await open()
  await user.click(button('GPU 드라이버'))
  expect(api.driver).not.toHaveBeenCalled()
  expect(dialog().getByText('AMD Radeon 780M Graphics')).toBeTruthy()
  expect(dialog().queryByRole('button', { name: '공식 드라이버 페이지 열기' })).toBeNull()
  expect(dialog().queryByText(/Game Ready|Studio/)).toBeNull()
  await user.click(button('AMD 자동 감지·통합 페이지'))
  expect(api.driver).toHaveBeenCalledExactlyOnceWith(52, 0, 0)
  expect(api.install).not.toHaveBeenCalled()
})

it('explains GeForce searches and Radeon support links in About without starting a lookup', async () => {
  const user = await open()
  await user.click(button('다하고래 정보 및 라이선스'))
  const about = await screen.findByRole('dialog', { name: '다하고래 v0.3.0' })
  const note = within(about).getByText('GPU 드라이버').parentElement?.textContent
  expect(note).toContain('GeForce GTX 10·16 / RTX 20·30·40·50')
  expect(note).toMatch(/GTX 10은 보안 업데이트.*Game Ready.*Studio/)
  expect(note).toMatch(/Radeon.*모델.*자동 감지.*통합/)
  expect(api.lookupDrivers).not.toHaveBeenCalled()
  expect(api.driver).not.toHaveBeenCalled()
})

it('offers all vendors after a local lookup error and can detect and requery without changing tabs', async () => {
  vi.mocked(api.lookupDrivers)
    .mockRejectedValueOnce('조회 실패')
    .mockResolvedValueOnce({ generation: 8, drivers: inspection.drivers })
  const user = await open()
  expect(api.lookupDrivers).not.toHaveBeenCalled()
  await user.click(button('GPU 드라이버'))
  expect(api.driver).not.toHaveBeenCalled()
  await user.click(dialog().getByRole('button', { name: 'AMD' }))
  expect(api.driver).toHaveBeenCalledWith(null, 0, 1)
  await user.click(dialog().getByRole('button', { name: '내 PC 감지' }))
  expect(await screen.findByText('NVIDIA GeForce RTX 4080')).toBeTruthy()
  expect(api.lookupDrivers).toHaveBeenCalledTimes(2)
  expect(screen.getByRole('dialog').textContent).toContain('GeForce RTX 40 Series')
  await user.click(button('NVIDIA 수동 검색 열기'))
  expect(api.driver).toHaveBeenLastCalledWith(8, 0, 0)
  expect(button('유틸리티 센터').getAttribute('aria-current')).toBe('page')
  expect(api.install).not.toHaveBeenCalled()
  expect(api.scan).not.toHaveBeenCalled()
})

it('offers separate Game Ready, Studio and manual page indices for the same version, only on click', async () => {
  vi.mocked(api.lookupDrivers).mockResolvedValueOnce({ generation: 30, drivers: [verified3060] })
  const user = await open()
  await user.click(button('GPU 드라이버'))
  expect(api.lookupDrivers).toHaveBeenCalledTimes(1)
  expect(api.driver).not.toHaveBeenCalled()
  expect(api.detect).not.toHaveBeenCalled()
  expect(screen.getByRole('dialog').textContent).toContain('Windows 11 Pro')
  expect(dialog().getAllByText('610.12')).toHaveLength(2)
  for (const [index, name] of [
    'Game Ready 공식 페이지 열기',
    'Studio 공식 페이지 열기',
    'NVIDIA 수동 검색 열기',
  ].entries()) {
    const target = button(name)
    expect(target.getAttribute('title')).toBe(verified3060.links[index].url)
    await user.click(target)
    expect(api.driver).toHaveBeenLastCalledWith(30, 0, index)
  }
  expect(api.driver).toHaveBeenCalledTimes(3)
  expect(api.install).not.toHaveBeenCalled()
  expect(api.scan).not.toHaveBeenCalled()
})

it('offers the GTX 10 security page and manual search without advertising old Studio releases', async () => {
  const pascal: Inspection['drivers'][number] = {
    ...manual3060,
    model: 'NVIDIA GeForce GTX 1080 Ti',
    family: 'GeForce 10 Series',
    selection: 'GeForce 10 Series | GeForce GTX 1080 Ti | Windows 11',
    links: [
      {
        vendor: 'NVIDIA',
        manual: false,
        url: 'https://www.nvidia.com/ko-kr/drivers/details/280037/',
        release: { channel: 'security', version: '582.78' },
      },
      ...manual3060.links,
    ],
  }
  vi.mocked(api.lookupDrivers).mockResolvedValueOnce({ generation: 12, drivers: [pascal] })
  const user = await open()
  await user.click(button('GPU 드라이버'))
  expect(api.driver).not.toHaveBeenCalled()
  expect(dialog().getByText('582.78')).toBeTruthy()
  expect(dialog().queryByText(/Game Ready|Studio/)).toBeNull()
  await user.click(button('보안 업데이트 공식 페이지 열기'))
  expect(api.driver).toHaveBeenLastCalledWith(12, 0, 0)
  await user.click(button('NVIDIA 수동 검색 열기'))
  expect(api.driver).toHaveBeenLastCalledWith(12, 0, 1)
  expect(api.install).not.toHaveBeenCalled()
})

it('refreshes inside the inspection tab and replaces stale versions with the manual page on timeout', async () => {
  vi.mocked(api.startup).mockResolvedValueOnce({
    ...initial,
    inspection: { ...inspection, drivers: [manual3060] },
  })
  vi.mocked(api.lookupDrivers)
    .mockResolvedValueOnce({ generation: 31, drivers: [verified3060] })
    .mockResolvedValueOnce({ generation: 32, drivers: [{ ...manual3060, failure: 'timeout' }] })
  const user = await open()
  await user.click(button('사양 · 자동 검수'))
  expect(api.lookupDrivers).not.toHaveBeenCalled()
  await user.click(button('GPU 드라이버'))
  await user.click(button('Studio 공식 페이지 열기'))
  expect(api.driver).toHaveBeenCalledWith(31, 0, 1)
  await user.click(dialog().getByText('닫기'))
  await user.click(button('GPU 드라이버'))
  expect(api.lookupDrivers).toHaveBeenCalledTimes(2)
  expect(api.driver).toHaveBeenLastCalledWith(32, 0, 0)
  expect(api.driver).toHaveBeenCalledTimes(2)
  expect(dialog().queryByText('610.12')).toBeNull()
  expect(dialog().getByRole('status').textContent).toContain('5초')
  expect(screen.getByRole('dialog').textContent).toContain(manual3060.selection)
  expect(api.install).not.toHaveBeenCalled()
  expect(api.scan).not.toHaveBeenCalled()
})

it.each(['unavailable', 'invalidResult'] as const)(
  'opens only the verified manual link for %s and leaves a retry on browser failure',
  async (failure) => {
    vi.mocked(api.lookupDrivers).mockResolvedValueOnce({
      generation: 33,
      drivers: [{ ...manual3060, failure }],
    })
    vi.mocked(api.driver).mockRejectedValueOnce('브라우저 실행 실패')
    const user = await open()
    await user.click(button('GPU 드라이버'))
    expect(api.driver).toHaveBeenCalledExactlyOnceWith(33, 0, 0)
    expect((await screen.findByRole('alert')).textContent).toContain('브라우저 실행 실패')
    expect(dialog().queryByRole('button', { name: /공식 페이지 열기/ })).toBeNull()
    await user.click(button('NVIDIA 수동 검색 열기'))
    expect(api.driver).toHaveBeenCalledTimes(2)
    expect(api.driver).toHaveBeenLastCalledWith(33, 0, 0)
    expect(api.install).not.toHaveBeenCalled()
  },
)

it('retains vendor shortcuts, unknown model and OS guidance with no automatic launch', async () => {
  vi.mocked(api.lookupDrivers).mockResolvedValueOnce({
    generation: 45,
    drivers: [
      arcGuide,
      { ...initial.driverFallback, model: '미등록 GPU X' },
      { ...manual3060, selection: undefined, windows: null },
    ],
  })
  const user = await open()
  await user.click(button('GPU 드라이버'))
  expect(api.driver).not.toHaveBeenCalled()
  expect(screen.getByRole('dialog').textContent).toContain('미등록 GPU X')
  expect(screen.getByRole('dialog').textContent).toContain('Windows 버전 미확인')
  await user.click(button('Intel 드라이버 열기'))
  expect(api.driver).toHaveBeenLastCalledWith(45, 0, 0)
  await user.click(button('Intel 수동 검색 열기'))
  expect(api.driver).toHaveBeenLastCalledWith(45, 0, 1)
  await user.click(button('AMD'))
  expect(api.driver).toHaveBeenLastCalledWith(45, 1, 1)
  await user.click(button('NVIDIA 수동 검색 열기'))
  expect(api.driver).toHaveBeenLastCalledWith(45, 2, 0)
  expect(api.install).not.toHaveBeenCalled()
})

it('does not open an arbitrary browser target on a hybrid machine', async () => {
  vi.mocked(api.lookupDrivers).mockResolvedValueOnce({
    generation: 49,
    drivers: [arcGuide, verified3060, { ...manual3060, failure: 'timeout' }],
  })
  const user = await open()
  await user.click(button('GPU 드라이버'))
  expect(api.driver).not.toHaveBeenCalled()
  await user.click(button('Studio 공식 페이지 열기'))
  expect(api.driver).toHaveBeenLastCalledWith(49, 1, 1)
  await user.click(dialog().getAllByRole('button', { name: 'NVIDIA 수동 검색 열기' })[1])
  expect(api.driver).toHaveBeenLastCalledWith(49, 2, 0)
})

it('prevents overlapping requests and ignores a late failure after leaving the tab', async () => {
  let finish!: (value: Awaited<ReturnType<typeof api.lookupDrivers>>) => void
  vi.mocked(api.lookupDrivers).mockReturnValueOnce(
    new Promise((resolve) => {
      finish = resolve
    }),
  )
  const user = await open()
  await user.click(button('GPU 드라이버'))
  expect(button('드라이버 조회 중').hasAttribute('disabled')).toBe(true)
  await user.click(button('드라이버 조회 중'))
  expect(api.lookupDrivers).toHaveBeenCalledTimes(1)
  await user.click(button('안전 마무리'))
  await act(async () => finish({ generation: 77, drivers: [{ ...manual3060, failure: 'timeout' }] }))
  expect(api.driver).not.toHaveBeenCalled()
  await user.click(button('유틸리티 센터'))
  expect(screen.queryByRole('dialog')).toBeNull()
  expect(button('GPU 드라이버').hasAttribute('disabled')).toBe(false)
})

it('respects closing the fallback dialog while a manual detection is in progress', async () => {
  let finish!: (value: Inspection) => void
  vi.mocked(api.detect).mockReturnValueOnce(
    new Promise((resolve) => {
      finish = resolve
    }),
  )
  const user = await open()
  await user.click(button('GPU 드라이버'))
  await user.click(dialog().getByRole('button', { name: '내 PC 감지' }))
  await user.click(dialog().getByText('닫기'))
  await act(async () => finish(inspection))
  expect(api.lookupDrivers).toHaveBeenCalledTimes(1)
  expect(api.driver).not.toHaveBeenCalled()
  expect(screen.queryByRole('dialog')).toBeNull()
})

it('keeps the log drawer available after queue events, cancellation and a failed expert job', async () => {
  const user = await open()
  const progress: Queue = {
    jobs: [
      { id: 'procexp', phase: 'checking', message: '검증 중', version: null, reboot: false },
      { id: 'autoruns', phase: 'queued', message: '대기 중', version: null, reboot: false },
    ],
    log: [{ id: 'procexp', phase: 'checking', message: '검증 중' }],
    mode: 'ensure',
    done: 0,
    stopping: false,
  }
  let complete!: (q: Queue) => void
  vi.mocked(api.install).mockReturnValueOnce(
    new Promise<Queue>((resolve) => {
      complete = resolve
    }),
  )
  await user.click(button(/전문가 도구/))
  await user.click(tile('Process Explorer'))
  await user.click(tile('Autoruns'))
  await user.click(button(/전문가 도구/))
  await user.click(button('선택 설치·업데이트'))
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledWith(['procexp', 'autoruns'], 'ensure', false)
  const publish = vi.mocked(on).mock.calls.find(([name]) => name === 'queue-progress')![1] as (
    q: Queue,
  ) => void
  await act(async () => publish(progress))
  await user.click(button('작업 로그'))
  const list = screen.getByRole('log')
  expect(list.textContent).toContain('검증 중')
  let height = 300
  Object.defineProperties(list, {
    scrollHeight: { get: () => height },
    clientHeight: { value: 100 },
  })
  const entry = { ...progress.log[0], phase: 'installing' as const, message: '설치 중' }
  await act(async () => publish({ ...progress, log: [...progress.log, entry] }))
  expect(list.scrollTop).toBe(300)
  list.scrollTop = 25
  fireEvent.scroll(list)
  height = 400
  await act(async () => publish({ ...progress, log: [...progress.log, entry, entry] }))
  expect(list.scrollTop).toBe(25)
  await user.click(button('백그라운드로'))
  expect(screen.getByRole('progressbar').getAttribute('max')).toBe('2')
  await user.click(button('남은 작업 취소'))
  expect(api.cancel).toHaveBeenCalledTimes(1)
  const failed = { ...progress.jobs[0], phase: 'failed' as const, message: '검증 실패' }
  const cancelled = { ...progress.jobs[1], phase: 'cancelled' as const, message: '시작 전 취소' }
  await act(async () =>
    complete({
      ...progress,
      jobs: [failed, cancelled],
      done: 2,
      stopping: true,
      log: [...progress.log, failed, cancelled],
    }),
  )
  await user.click(button('작업 내역'))
  await user.click(button('작업 로그'))
  expect(screen.getByRole('log').textContent).toContain('시작 전 취소')
  await user.click(button(/실패 1개 재시도/))
  expect(dialog().getByText('Process Explorer')).toBeTruthy()
  expect(dialog().queryByText('Autoruns')).toBeNull()
  expect(api.install).toHaveBeenCalledTimes(1)
})
