// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App } from '../src/App'
import { api, on } from '../src/bridge'
import type { App as Program, Availability, Inspection, Preset, Queue, Startup } from '../src/model'
import { filterApps, officialDownload, valueText } from '../src/model'
import { drawCard, wrap } from '../src/cardImage'
import { cardFixture, sample } from './cardFixture'
import projectLicense from '../../LICENSE?raw'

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
    review: vi.fn(),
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
    assessment: cardFixture.assessment,
    checks: [{ title: '주사율', level: 'good', detail: '60 Hz', source: '예시 API', link: 'display' }],
    parts: [
      {
        title: 'CPU',
        kind: 'cpu',
        integrated: null,
        kindSource: null,
        facts: [{ label: '모델명', value: '테스트 CPU', source: '제공자', bytes: null }],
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
const firstBatch = {
  batchId: 1,
  revision: 1,
  retries: 0,
  blockedIds: [],
  rebootRequired: false,
}

it('sends only explicitly confirmed update IDs and offers retry', async () => {
  const q: Queue = {
    ...firstBatch,
    done: 1,
    log: [],
    jobs: [
      { id: version.id, attempt: 1, phase: 'failed', message: '조회 오류', version, reboot: false },
    ],
    mode: 'updates',
    stopping: false,
  }
  vi.mocked(api.install).mockResolvedValue(q)
  const user = await open()
  await user.click(button('전체 버전 확인'))
  await user.click(await screen.findByRole('button', { name: '일괄 업데이트 1개' }))
  expect(api.install).not.toHaveBeenCalled()
  await user.click(within(screen.getByRole('dialog')).getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledWith(['Bandisoft.Bandizip'], 'updates', false, undefined)
  await user.click(await screen.findByRole('button', { name: /실패 1개 재시도/ }))
  expect(api.install).toHaveBeenCalledTimes(1)
  expect(screen.getByRole('dialog').textContent).toContain('1개 앱 업데이트 확인')
})
it('clears a rejected memo only on explicit request after a successful rescan', async () => {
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
  await user.click(button('메모 비우고 다시 감지'))
  await user.click(button('출고 카드 보기'))
  expect((screen.getByRole('textbox', { name: /세팅 메모/ }) as HTMLTextAreaElement).value).toBe('')
  expect(api.copy).not.toHaveBeenCalled()
})
const editor = () => screen.getByRole('textbox', { name: /세팅 메모/ }) as HTMLTextAreaElement

it('displays the Rust sample verdict and warning even with seven good settings, then renders that same card', async () => {
  const report = {
    ...inspection.report,
    assessment: sample.assessment,
    checks: Array.from({ length: 7 }, (_, i) => ({
      ...inspection.report.checks[0],
      title: '설정 ' + i,
    })),
    parts: [{ ...inspection.report.parts[0], title: '메모리', kind: 'ram' as const }],
  }
  vi.mocked(api.startup).mockResolvedValue({ ...initial, inspection: { ...inspection, report } })
  vi.mocked(api.card).mockResolvedValue(sample)
  const user = await open()
  await user.click(button('사양 · 자동 검수'))
  const warning = sample.assessment.components[0].message
  expect(screen.getByText('정상 7')).toBeTruthy()
  expect(screen.getByText('출고 전 확인 필요')).toBeTruthy()
  expect(screen.getAllByText(warning)).toHaveLength(1)
  await user.click(button('부품별 사양'))
  expect(within(screen.getByRole('article')).getByText(warning)).toBeTruthy()
  await user.click(button('출고 카드 보기'))
  await screen.findByAltText('PC 출고 카드 미리보기')
  expect(drawCard).toHaveBeenCalledWith(sample)
  const card = within(screen.getByRole('region', { name: '출고 카드' }))
  expect(card.getByText(warning)).toBeTruthy()
  expect(card.getByText('종합 결과 출고 전 확인 필요')).toBeTruthy()
})
const draft = '전원 설정 확인\n모니터 144 Hz'

async function editAndRescan() {
  vi.mocked(api.startup).mockResolvedValue({ ...initial, inspection })
  vi.mocked(api.card).mockImplementation(async (_, memo) => ({ ...cardFixture, memo }))
  const user = await open()
  await user.click(button('출고 카드'))
  fireEvent.change(editor(), { target: { value: draft } })
  await screen.findByAltText('PC 출고 카드 미리보기')
  await user.click(button('사양 · 자동 검수'))
  await user.click(button('다시 감지'))
  return user
}

it('cancels without rescanning, then keeps the in-memory draft with the next generation for both copies', async () => {
  vi.mocked(api.detect).mockResolvedValue({ ...inspection, generation: 2, time: '20261221_111213' })
  const user = await editAndRescan()
  await user.click(button('취소'))
  expect(api.detect).not.toHaveBeenCalled()
  await user.click(button('출고 카드 보기'))
  expect(editor().value).toBe(draft)
  await user.click(button('사양 · 자동 검수'))
  await user.click(button('다시 감지'))
  await user.click(button('메모 유지하고 다시 감지'))
  await screen.findByText(/2026-12-21 11:12:13 감지 ·/)
  await user.click(button('출고 카드 보기'))
  expect(editor().value).toBe(draft)
  await screen.findByAltText('PC 출고 카드 미리보기')
  expect(api.card).toHaveBeenLastCalledWith(2, draft)
  await user.click(button('이미지 복사 (PNG)'))
  await user.click(button('텍스트 복사'))
  expect(vi.mocked(api.copy).mock.calls).toEqual([
    [2, draft, { format: 'png', image: 'ZmFrZQ==' }],
    [2, draft, { format: 'text' }],
  ])
  expect(JSON.stringify(localStorage)).not.toContain('전원 설정')
  expect(JSON.stringify(sessionStorage)).not.toContain('전원 설정')
})

it('keeps the draft if a scan fails after a clear request and never shares the old card', async () => {
  let reject!: (error: Error) => void
  vi.mocked(api.detect)
    .mockReturnValueOnce(
      new Promise((_, fail) => {
        reject = fail
      }),
    )
    .mockResolvedValueOnce({ ...inspection, generation: 2 })
  const user = await editAndRescan()
  await user.click(button('메모 비우고 다시 감지'))
  await user.click(button('출고 카드'))
  expect(screen.queryByAltText('PC 출고 카드 미리보기')).toBeNull()
  for (const label of ['이미지 복사 (PNG)', '텍스트 복사']) {
    expect(button(label).hasAttribute('disabled')).toBe(true)
  }
  await act(async () => reject(new Error('감지 실패')))
  expect(editor().value).toBe(draft)
  expect(button('텍스트 복사').hasAttribute('disabled')).toBe(true)
  expect(api.copy).not.toHaveBeenCalled()
  await user.click(button('내 PC 감지'))
  await user.click(button('출고 카드 보기'))
  await screen.findByAltText('PC 출고 카드 미리보기')
  expect(api.card).toHaveBeenLastCalledWith(2, draft)
})

it('rejects a stale generation and does not prompt for an empty memo', async () => {
  vi.mocked(api.startup).mockResolvedValue({ ...initial, inspection: { ...inspection, generation: 4 } })
  vi.mocked(api.detect).mockResolvedValue({ ...inspection, generation: 3 })
  const user = await open()
  await user.click(button('사양 · 자동 검수'))
  await user.click(button('다시 감지'))
  expect(screen.queryByRole('dialog')).toBeNull()
  expect(api.detect).toHaveBeenCalledOnce()
  await screen.findByText(/이전 감지 결과입니다/)
  await user.click(button('출고 카드'))
  expect(screen.queryByText('텍스트 복사')).toBeNull()
  expect(api.card).not.toHaveBeenCalled()
})

it('ignores a late PNG from a previous generation and prevents rescans while copying', async () => {
  vi.mocked(api.startup).mockResolvedValue({ ...initial, inspection })
  vi.mocked(api.detect).mockResolvedValue({ ...inspection, generation: 2 })
  vi.mocked(api.card).mockResolvedValue(cardFixture)
  let late!: (value: string) => void
  vi.mocked(drawCard)
    .mockReturnValueOnce(
      new Promise((resolve) => {
        late = resolve
      }),
    )
    .mockResolvedValueOnce('data:image/png;base64,bmV3')
  const user = await open()
  await user.click(button('출고 카드'))
  await waitFor(() => expect(drawCard).toHaveBeenCalledOnce())
  await user.click(button('사양 · 자동 검수'))
  await user.click(button('다시 감지'))
  await user.click(button('출고 카드 보기'))
  const image = await screen.findByAltText('PC 출고 카드 미리보기')
  await act(async () => late('data:image/png;base64,b2xk'))
  expect(image.getAttribute('src')).toBe('data:image/png;base64,bmV3')
  let copied!: () => void
  vi.mocked(api.copy).mockReturnValueOnce(
    new Promise((resolve) => {
      copied = resolve
    }),
  )
  await user.click(button('이미지 복사 (PNG)'))
  expect(api.copy).toHaveBeenCalledWith(2, '', { format: 'png', image: 'bmV3' })
  expect(editor().disabled).toBe(true)
  await user.click(button('사양 · 자동 검수'))
  expect(button('다시 감지').hasAttribute('disabled')).toBe(true)
  expect(api.detect).toHaveBeenCalledOnce()
  await act(async () => copied())
  expect(button('다시 감지').hasAttribute('disabled')).toBe(false)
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
  const project = await screen.findByText('다하고래 소스 라이선스 · MIT')
  await user.click(project)
  expect(project.closest('details')?.open).toBe(true)
  expect(project.nextElementSibling?.textContent).toBe(projectLicense)
  expect(projectLicense).toContain('Permission is hereby granted, free of charge')
  await user.click(await screen.findByText('오픈소스 및 글꼴 라이선스'))
  const list = screen.getByLabelText('구성 요소') as HTMLSelectElement
  expect(list.selectedOptions[0].textContent).toContain('pretendard')
  expect(screen.getByRole('dialog').textContent).toContain('SIL OPEN FONT LICENSE')
  const loader = Array.from(list.options).find((option) =>
    option.textContent?.includes('WebView2LoaderStatic'),
  )!
  await user.selectOptions(list, loader)
  expect(screen.getByRole('dialog').textContent).toContain('The ANTLR Project')
  await user.click(screen.getByText('Rust 표준 라이브러리 및 빌드 도구 고지'))
  const tools = (await screen.findByLabelText('표준 라이브러리 및 빌드 도구')) as HTMLSelectElement
  expect(tools.selectedOptions[0].textContent).toContain('Rust Standard Library')
  expect(screen.getByRole('dialog').textContent).toContain('The Rust Project Developers')
  expect(api.tool).not.toHaveBeenCalled()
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
  await user.click(button('일괄 업데이트 1개'))
  const review = screen.getByRole('dialog')
  expect(review.textContent).toContain('Kakao.KakaoTalk')
  expect(review.textContent).not.toContain('반디집')
  expect(api.install).not.toHaveBeenCalled()
})

it('an update-only batch keeps unrelated selections and reports a restart', async () => {
  vi.mocked(api.startup).mockResolvedValue({ ...initial, availability: [version] })
  vi.mocked(api.install).mockResolvedValue({
    ...firstBatch,
    rebootRequired: true,
    mode: 'updates',
    stopping: false,
    done: 1,
    log: [],
    jobs: [
      {
        id: version.id,
        attempt: 1,
        phase: 'succeeded',
        message: '업데이트 완료',
        version: { ...version, installed: '2', state: 'current' },
        reboot: true,
      },
    ],
  })
  const user = await open()
  await user.click(screen.getByRole('checkbox', { name: '카카오톡' }))
  await user.click(button('일괄 업데이트 1개'))
  await user.click(within(screen.getByRole('dialog')).getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(
    await screen.findByText(
      /설치 창이 모두 닫힌 뒤 Windows를 다시 시작하세요. 자동으로 재부팅하지 않습니다./,
    ),
  ).toBeTruthy()
  expect(api.install).toHaveBeenCalledWith(['Bandisoft.Bandizip'], 'updates', false, undefined)
  expect(screen.getByRole('checkbox', { name: '카카오톡' }).getAttribute('aria-checked')).toBe('true')
})

it('never copies the previous card while checking an edited memo', async () => {
  vi.mocked(api.startup).mockResolvedValue({ ...initial, inspection })
  vi.mocked(api.card).mockResolvedValueOnce(cardFixture).mockRejectedValue('식별자 확인 필요')
  vi.mocked(api.copy).mockResolvedValue(undefined)
  const user = await open()
  await user.click(button('출고 카드'))
  const first = await screen.findByAltText('PC 출고 카드 미리보기')
  expect(screen.getByText(`감지 일시 ${cardFixture.detectedAt} · 다하고래 v0.3.1 HF4`)).toBeTruthy()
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

it('offers the current text safely if an oversized PNG cannot be produced', async () => {
  vi.mocked(api.startup).mockResolvedValueOnce({ ...initial, inspection })
  vi.mocked(api.card).mockResolvedValueOnce({ ...sample, memo: null })
  vi.mocked(drawCard).mockRejectedValueOnce(
    new Error('이미지에 담을 수 있는 길이를 초과했습니다. 텍스트 복사를 이용하세요.'),
  )
  const user = await open()
  await user.click(button('출고 카드'))
  await screen.findByText(/텍스트 복사를 이용하세요/)
  expect(button('이미지 복사 (PNG)').hasAttribute('disabled')).toBe(true)
  expect(button('텍스트 복사').hasAttribute('disabled')).toBe(false)
  await user.click(button('텍스트 복사'))
  expect(api.copy).toHaveBeenCalledExactlyOnceWith(inspection.generation, '', { format: 'text' })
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
  ['NAVER.Whale', '네이버 웨일'],
  ['Discord.Discord', 'Discord'],
  ['Valve.Steam', 'Steam'],
]
const diagnostics = [
  ['CPUID.CPU-Z', 'CPU-Z'],
  ['TechPowerUp.GPU-Z', 'GPU-Z'],
  ['CPUID.HWMonitor', 'HWMonitor Free'],
  ['CrystalDewWorld.CrystalDiskInfo', 'CrystalDiskInfo'],
  ['CrystalDewWorld.CrystalDiskMark', 'CrystalDiskMark'],
]
const mixedSix = [...essentials, diagnostics[0]]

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

function completedBatch(ids: string[], mode: Queue['mode']): Queue {
  return {
    ...firstBatch,
    mode,
    done: ids.length,
    stopping: false,
    log: [],
    jobs: ids.map((id) => ({
      id,
      attempt: 1,
      phase: 'succeeded',
      message: '완료',
      version: null,
      reboot: false,
    })),
  }
}

it('excludes retired BandiView from links and bulk updates even with a stale version result', async () => {
  const retired = 'Bandisoft.BandiView'
  expect(officialDownload(retired)).toBeUndefined()
  const ids = [...essentials, ...diagnostics].map(([id]) => id)
  const user = await withTwoPacks([...ids, retired].map((id) => ({ ...version, id })))
  expect(screen.queryByRole('checkbox', { name: '반디뷰' })).toBeNull()
  expect(button('업데이트 가능 10개')).toBeTruthy()
  await user.click(button('일괄 업데이트 10개'))
  expect(screen.getByRole('dialog').textContent).not.toMatch(/반디뷰|BandiView/)
  vi.mocked(api.install).mockResolvedValueOnce(completedBatch(ids, 'updates'))
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith(ids, 'updates', false, undefined)
})

it('keeps HWMonitor Free in the five-app inspection pack and sends its exact WinGet ID', async () => {
  const user = await withTwoPacks()
  await user.click(button(/PC 점검/))
  const ids = diagnostics.map(([id]) => id)
  expect(selected('HWMonitor Free')).toBe(true)
  expect(screen.queryByRole('checkbox', { name: /HWiNFO|HWMonitor PRO/i })).toBeNull()
  expect(screen.getAllByRole('checkbox', { checked: true })).toHaveLength(5)
  vi.mocked(api.install).mockResolvedValue(completedBatch(ids, 'ensure'))
  await user.click(button('선택 설치·업데이트'))
  const link = dialog().getByRole('button', { name: 'HWMonitor Free 공식 라이선스' })
  expect(link.title).toBe('https://download.cpuid.com/hwmonitor/hwm_readme.pdf#page=7')
  await user.click(link)
  expect(api.tool).toHaveBeenCalledExactlyOnceWith({ terms: 'CPUID.HWMonitor' })
  expect(disabled(button('작업 시작'))).toBe(true)
  expect(api.install).not.toHaveBeenCalled()
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith(ids, 'ensure', false, undefined)
})

it('shows commercial limits on updates and opens terms without altering consent or batch mode', async () => {
  const ids = ['Bandisoft.Bandizip', 'Valve.Steam']
  const user = await withTwoPacks(ids.map((id) => ({ ...version, id })))
  await user.click(button('일괄 업데이트 2개'))
  expect(dialog().getByText(/복제·배포에는 서면 승인/)).toBeTruthy()
  expect(dialog().getByText(/개인·비상업적/)).toBeTruthy()
  const check = dialog().getByRole('checkbox')
  await user.click(dialog().getByRole('button', { name: '반디집 공식 약관' }))
  expect(api.tool).toHaveBeenCalledWith({ terms: 'Bandisoft.Bandizip' })
  expect(disabled(button('작업 시작'))).toBe(true)
  await user.click(check)
  await user.click(dialog().getByRole('button', { name: 'Steam 공식 약관' }))
  expect(api.tool).toHaveBeenLastCalledWith({ terms: 'Valve.Steam' })
  expect(disabled(button('작업 시작'))).toBe(false)
  expect(api.install).not.toHaveBeenCalled()
  vi.mocked(api.install).mockResolvedValue(completedBatch(ids, 'updates'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith(ids, 'updates', false, undefined)
})

it('offers all fifteen built-in terms in About without scanning or opening third parties automatically', async () => {
  const user = await withTwoPacks()
  await user.click(button('다하고래 정보 및 라이선스'))
  await user.click(await screen.findByText('외부 프로그램 이용 조건'))
  expect(dialog().getAllByRole('listitem')).toHaveLength(15)
  expect(screen.getByRole('dialog').textContent).not.toMatch(/반디뷰|BandiView/)
  expect(dialog().getByRole('button', { name: 'GPU-Z 공식 라이선스 안내' }).title).toBe(
    'https://www.techpowerup.com/gpuz/',
  )
  expect(dialog().queryByText('외부 앱')).toBeNull()
  expect(api.tool).not.toHaveBeenCalled()
  expect(api.scan).not.toHaveBeenCalled()
  expect(api.install).not.toHaveBeenCalled()
  await user.click(dialog().getByRole('button', { name: 'Autoruns 공식 약관' }))
  expect(api.tool).toHaveBeenCalledExactlyOnceWith({ terms: 'autoruns' })
})

function sixApps(retries: number, success: boolean): Queue {
  const jobs = mixedSix.map(([id], index) => ({
    id,
    attempt: 1,
    phase: 'succeeded' as const,
    version: { ...version, id, state: 'current' as const, installed: '2' },
    message: '설치 버전 확인 완료',
    reboot: index === 0,
  }))
  const target = jobs[5]
  const failed = {
    ...target,
    phase: 'failed' as const,
    message: '종료 코드 0x80072EE7 · 이름 확인 실패',
    version: { ...version, id: target.id, state: 'missing' as const, installed: null },
  }
  const last = { ...(success ? target : failed), attempt: retries + 1 }
  const earlier = Array.from({ length: retries }, (_, i) => ({ ...failed, attempt: i + 1 }))
  return {
    ...firstBatch,
    retries,
    revision: 24 + retries * 4,
    done: 6,
    stopping: false,
    mode: 'ensure',
    rebootRequired: true,
    jobs: [...jobs.slice(0, 5), last],
    log: [...jobs.slice(0, 5), ...earlier, last],
  }
}

it.each([null, '25.10'])(
  'HF4 keeps an unlinked registration (%s) out of failures, success and retries',
  async (installed) => {
    const user = await withTwoPacks()
    const batch = sixApps(0, true)
    const kakao = batch.jobs[1]
    kakao.phase = 'updateCheck'
    kakao.message = 'Windows에 설치됨 · WinGet 연결 불가. 앱 자체 업데이트를 확인하세요.'
    kakao.version = { id: kakao.id, state: 'unlinked', installed, latest: '26.0', note: kakao.message }
    vi.mocked(api.install).mockResolvedValueOnce(batch)
    await user.click(button(/기본 필수/))
    await user.click(tile('CPU-Z'))
    await user.click(button('선택 설치·업데이트'))
    await user.click(dialog().getByRole('checkbox'))
    await user.click(button('작업 시작'))
    expect(dialog().getByText('6 / 6개 처리')).toBeTruthy()
    expect(dialog().getByText(/완료 5 · 실패 0 · 설치됨 · 업데이트 확인 필요 1/)).toBeTruthy()
    expect(dialog().getByText('설치됨 · 업데이트 확인 필요')).toBeTruthy()
    expect(dialog().queryByRole('button', { name: /재시도/ })).toBeNull()
    await user.click(dialog().getByText('닫기'))
    expect(selected('카카오톡')).toBe(false)
    expect(tile('카카오톡').textContent).toContain('설치됨 · 업데이트 확인 필요')
    expect(tile('카카오톡').textContent).not.toContain('최신')
    expect(tile('카카오톡').textContent).toContain(installed ?? '버전 미확인')
    await user.click(button('확인 필요 1개'))
    expect(tile('카카오톡').textContent).toContain('앱 자체 업데이트')
    expect(api.install).toHaveBeenCalledExactlyOnceWith(
      mixedSix.map(([id]) => id),
      'ensure',
      false,
      undefined,
    )
  },
)

it('HF4 submits one update-only request while a repeated start is still waiting for IPC', async () => {
  const user = await withTwoPacks([version])
  let finish!: (queue: Queue) => void
  vi.mocked(api.install).mockReturnValueOnce(
    new Promise<Queue>((resolve) => {
      finish = resolve
    }),
  )
  await user.click(button('일괄 업데이트 1개'))
  await user.click(dialog().getByRole('checkbox'))
  await user.dblClick(button('작업 시작'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith([version.id], 'updates', false, undefined)
  expect(disabled(button('전체 버전 확인'))).toBe(true)
  expect(disabled(tile('반디집'))).toBe(true)
  await act(async () => finish(completedBatch([version.id], 'updates')))
  expect(dialog().getByText('1 / 1개 처리')).toBeTruthy()
  expect(api.install).toHaveBeenCalledTimes(1)
})

it('HF4 retries only the three actionable errors in a mixed six-app update batch', async () => {
  const ids = mixedSix.map(([id]) => id)
  const user = await withTwoPacks(ids.map((id) => ({ ...version, id })))
  const queue = sixApps(0, false)
  queue.mode = 'updates'
  queue.blockedIds = [ids[0]]
  const phases = ['succeeded', 'updateCheck', 'needsCheck', 'lookupError', 'denied', 'failed'] as const
  const states = ['current', 'unlinked', 'unknown', 'unavailable', 'update', 'update'] as const
  queue.jobs.forEach((job, i) => {
    job.phase = phases[i]
    job.version = { ...version, id: job.id, state: states[i] }
    job.message = '원래 결과 ' + i
  })
  queue.log = [...queue.jobs]
  vi.mocked(api.install).mockResolvedValueOnce(queue)
  await user.click(button('일괄 업데이트 6개'))
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(dialog().getByText('6 / 6개 처리')).toBeTruthy()
  expect(
    dialog().getByText(
      '완료 1 · 실패 1 · 설치됨 · 업데이트 확인 필요 1 · 설치 확인 필요 1 · 조회 오류 1 · 권한 거부 1',
    ),
  ).toBeTruthy()
  expect(dialog().getByText('재부팅 필요')).toBeTruthy()
  await user.click(button('실패·권한 거부·조회 오류 3개 재시도'))
  for (const [, name] of mixedSix.slice(0, 3)) expect(dialog().queryByText(name)).toBeNull()
  for (const [, name] of mixedSix.slice(3)) expect(dialog().getByText(name)).toBeTruthy()
  const jobs = queue.jobs.map((job, i) =>
    i < 3 ? job : { ...job, attempt: 2, phase: 'succeeded' as const, message: '재조회 완료' },
  )
  vi.mocked(api.install).mockResolvedValueOnce({
    ...queue,
    jobs,
    retries: 1,
    revision: queue.revision + 1,
    log: [...queue.log, ...jobs.slice(3)],
  })
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledTimes(2)
  expect(api.install).toHaveBeenLastCalledWith(ids.slice(3), 'updates', false, queue.batchId)
  expect(
    dialog().getByText(
      '완료 4 · 실패 0 · 설치됨 · 업데이트 확인 필요 1 · 설치 확인 필요 1 · 재시도 1회',
    ),
  ).toBeTruthy()
  expect(dialog().getByText('재부팅 필요')).toBeTruthy()
  expect(dialog().queryByRole('button', { name: /재시도/ })).toBeNull()
  await user.click(button('작업 로그'))
  const log = within(screen.getByRole('log'))
  expect(log.getAllByText(/원래 결과/)).toHaveLength(6)
  expect(log.getAllByText('재조회 완료')).toHaveLength(3)
})

it.each([1, 2])(
  'keeps all six final results, reboot and failure logs after %i retries',
  async (tries) => {
    const user = await withTwoPacks()
    vi.mocked(api.install).mockResolvedValueOnce(sixApps(0, false))
    await user.click(button(/기본 필수/))
    await user.click(tile('CPU-Z'))
    await user.click(button('선택 설치·업데이트'))
    await user.click(dialog().getByRole('checkbox'))
    await user.click(button('작업 시작'))
    expect(api.install).toHaveBeenCalledExactlyOnceWith(
      mixedSix.map(([id]) => id),
      'ensure',
      false,
      undefined,
    )
    expect(dialog().getByText(/완료 5 · 실패 1/)).toBeTruthy()
    expect(dialog().getByText('재부팅 필요')).toBeTruthy()
    await user.click(dialog().getByText('닫기'))
    vi.mocked(api.scan).mockResolvedValueOnce([
      { ...version, state: 'current', installed: '3.0.1', latest: '3.0.1' },
    ])
    await user.click(button('전체 버전 확인'))
    await user.click(button('작업 내역'))
    for (let attempt = 1; attempt <= tries; attempt++) {
      vi.mocked(api.install).mockResolvedValueOnce(sixApps(attempt, attempt === tries))
      if (attempt === 2) {
        await user.click(dialog().getByText('닫기'))
        await user.click(button('선택 항목 재시도'))
      } else await user.click(button('실패 1개 재시도'))
      expect(dialog().getByText('CPU-Z')).toBeTruthy()
      expect(dialog().queryByText('반디집')).toBeNull()
      expect(api.install).toHaveBeenCalledTimes(attempt)
      await user.click(dialog().getByRole('checkbox'))
      await user.click(button('작업 시작'))
      expect(api.install).toHaveBeenLastCalledWith(['CPUID.CPU-Z'], 'ensure', false, 1)
      expect(dialog().getByText('6 / 6개 처리')).toBeTruthy()
      expect(dialog().getByText('재부팅 필요')).toBeTruthy()
      for (const [, name] of mixedSix) expect(dialog().getAllByText(name)).toHaveLength(1)
    }
    expect(dialog().getByText(`완료 6 · 실패 0 · 재시도 ${tries}회`)).toBeTruthy()
    expect(dialog().queryByRole('button', { name: /재시도/ })).toBeNull()
    expect(dialog().queryByText(/0x80072EE7/)).toBeNull()
    await user.click(button('작업 로그'))
    const entries = within(screen.getByRole('log'))
    expect(entries.getByText('최초 실행')).toBeTruthy()
    expect(entries.getByText(`재시도 ${tries}회`)).toBeTruthy()
    expect(entries.getAllByText(/0x80072EE7/)).toHaveLength(tries)
    expect(entries.getAllByText('설치 버전 확인 완료')).toHaveLength(6)
    await user.click(dialog().getByText('닫기'))
    expect(tile('반디집').textContent).toContain('3.0.1')
    expect(screen.getByText('재부팅 필요')).toBeTruthy()
    expect(screen.queryAllByRole('checkbox', { checked: true })).toHaveLength(0)
  },
)

it('retains prior batches while a new job runs, rejects old events, and restores logs on a failed start', async () => {
  const prior: Queue = {
    ...firstBatch,
    done: 1,
    mode: 'ensure',
    stopping: false,
    rebootRequired: true,
    jobs: [
      {
        id: version.id,
        attempt: 1,
        phase: 'succeeded',
        message: '재시작 요청',
        version: null,
        reboot: true,
      },
    ],
    log: [{ id: version.id, attempt: 1, phase: 'succeeded', message: '이전 작업 완료' }],
  }
  vi.mocked(api.startup).mockResolvedValue({ ...initial, queue: prior })
  const user = await open()
  let finish!: (q: Queue) => void
  vi.mocked(api.install).mockReturnValueOnce(
    new Promise<Queue>((resolve) => {
      finish = resolve
    }),
  )
  await user.click(tile('카카오톡'))
  await user.click(button('선택 설치·업데이트'))
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  const publish = vi.mocked(on).mock.calls.find(([name]) => name === 'queue-progress')![1] as (
    q: Queue,
  ) => void
  const active: Queue = {
    ...prior,
    batchId: 2,
    revision: 3,
    done: 0,
    jobs: [
      {
        id: 'Kakao.KakaoTalk',
        attempt: 1,
        phase: 'installing',
        message: '현재 설치 중',
        version: null,
        reboot: false,
      },
    ],
    log: [],
  }
  await act(async () => publish(active))
  await act(async () => {
    publish({ ...prior, revision: 2000 })
    publish({ ...active, revision: 2, jobs: prior.jobs })
  })
  expect(dialog().getByText('현재 설치 중')).toBeTruthy()
  await user.selectOptions(screen.getByLabelText('설치 작업 선택'), '1')
  expect(dialog().getByRole('heading').textContent).toBe('이전 작업 #1')
  expect(dialog().queryByRole('button', { name: '남은 작업 취소' })).toBeNull()
  await user.click(button('작업 로그'))
  expect(screen.getByRole('log').textContent).toContain('이전 작업 완료')
  await user.click(button('진행 상황 보기'))
  const updated = {
    ...active.jobs[0],
    phase: 'skipped' as const,
    message: '이미 최신 상태입니다.',
    version: { ...version, id: active.jobs[0].id, state: 'current' as const, installed: '2' },
  }
  await act(async () =>
    finish({ ...active, revision: 4, done: 1, jobs: [updated], log: [updated], history: [prior] }),
  )
  await act(async () => publish(active))
  expect(dialog().getByText(/이미 설치됨 1/)).toBeTruthy()
  expect(dialog().getByText('이전 작업 · 재부팅 필요')).toBeTruthy()
  await user.click(dialog().getByText('닫기'))
  vi.mocked(api.install).mockRejectedValueOnce(new Error('다른 작업이 진행 중입니다.'))
  await user.click(tile('반디집'))
  await user.click(button('선택 설치·업데이트'))
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(screen.getByRole('alert').textContent).toContain('다른 작업')
  await user.click(button('작업 내역'))
  expect(dialog().getByText('이미 설치됨')).toBeTruthy()
  expect(dialog().getAllByRole('option')).toHaveLength(2)
})

const heldApp = {
  id: 'Bandisoft.Bandizip',
  reboot: false,
  running: false,
  exitUnconfirmed: false,
  installed: '8.01',
  releaseToken: 'pending-1',
}
const protectedStartup = {
  ...initial,
  availability: [version],
  recovery: { items: [heldApp], error: null, resetToken: null },
}
const clearRecovery = { recovery: { items: [], error: null, resetToken: null }, queue: null }
it('HF4 prevents retry from bypassing a recovered installation guard', async () => {
  const queue = completedBatch([version.id], 'updates')
  queue.jobs[0].phase = 'failed'
  queue.jobs[0].message = '과거 실패'
  vi.mocked(api.startup).mockResolvedValueOnce({ ...protectedStartup, queue })
  const user = await open()
  await user.click(button('작업 내역'))
  expect(disabled(button('실패 1개 재시도'))).toBe(true)
  await user.click(button('실패 1개 재시도'))
  expect(dialog().queryByText('작업 시작')).toBeNull()
  expect(api.install).not.toHaveBeenCalled()
})
it('HF4 restores holds without a queue and never includes them in bulk updates or presets', async () => {
  vi.mocked(api.startup).mockResolvedValueOnce(protectedStartup)
  const user = await open()
  expect(screen.getByText(/이전 설치 작업/)).toBeTruthy()
  expect(screen.getByText(/확인한 버전 8\.01/)).toBeTruthy()
  expect(disabled(tile('반디집'))).toBe(true)
  expect(disabled(button('일괄 업데이트 0개'))).toBe(true)
  await user.click(button(/기본 필수/))
  expect(selected('카카오톡')).toBe(true)
  expect(selected('반디집')).toBe(false)
  expect(api.install).not.toHaveBeenCalled()
  expect(api.scan).not.toHaveBeenCalled()
  vi.mocked(api.review).mockResolvedValueOnce(clearRecovery)
  await user.click(button('설치 상태 다시 확인'))
  expect(api.review).toHaveBeenCalledExactlyOnceWith()
  expect(disabled(tile('반디집'))).toBe(false)
  expect(disabled(button('일괄 업데이트 1개'))).toBe(false)
  expect(api.install).not.toHaveBeenCalled()
})

it('HF4 asks for explicit manual confirmation after checking unresolved installs', async () => {
  vi.mocked(api.startup).mockResolvedValueOnce(protectedStartup)
  const user = await open()
  expect(screen.queryByRole('button', { name: /보류 해제/ })).toBeNull()
  vi.mocked(api.review).mockResolvedValueOnce({ recovery: protectedStartup.recovery, queue: null })
  await user.click(button('설치 상태 다시 확인'))
  await user.click(button('반디집 보류 해제'))
  expect(disabled(button('보류 해제 확인'))).toBe(true)
  await user.click(dialog().getByRole('checkbox'))
  vi.mocked(api.review).mockResolvedValueOnce(clearRecovery)
  await user.click(button('보류 해제 확인'))
  expect(api.review).toHaveBeenLastCalledWith('pending-1')
  expect(disabled(tile('반디집'))).toBe(false)
  expect(api.install).not.toHaveBeenCalled()
})

it('HF4 RC01 keeps a target-version app held and asks about a possible restart after a lost exit', async () => {
  const recovery = {
    ...protectedStartup.recovery,
    items: [{ ...heldApp, installed: '8.03', exitUnconfirmed: true }],
  }
  vi.mocked(api.startup).mockResolvedValueOnce({ ...protectedStartup, recovery })
  const user = await open()
  expect(screen.getByText(/설치 종료 결과 미확인/).textContent).toContain('확인한 버전 8.03')
  expect(screen.getByText(/재부팅이 필요할 수 있습니다/)).toBeTruthy()
  expect(screen.queryByText('재부팅 필요')).toBeNull()
  expect(disabled(tile('반디집'))).toBe(true)
  expect(screen.queryByRole('button', { name: /보류 해제/ })).toBeNull()
  vi.mocked(api.review).mockResolvedValueOnce({ recovery, queue: null })
  await user.click(button('설치 상태 다시 확인'))
  expect(disabled(button('일괄 업데이트 0개'))).toBe(true)
  await user.click(button('반디집 보류 해제'))
  expect(dialog().getByRole('checkbox', { name: /필요한 Windows 재시작을 마쳤고/ })).toBeTruthy()
  expect(disabled(button('보류 해제 확인'))).toBe(true)
  await user.click(button('취소'))
  expect(disabled(tile('반디집'))).toBe(true)
  expect(api.review).toHaveBeenCalledExactlyOnceWith()
  expect(api.install).not.toHaveBeenCalled()
})

it.each([true, false])(
  'HF4 blocks release while running or pending reboot (running %s)',
  async (running) => {
    const recovery = {
      ...protectedStartup.recovery,
      items: [{ ...heldApp, running, reboot: !running, releaseToken: null }],
    }
    vi.mocked(api.startup).mockResolvedValueOnce({ ...protectedStartup, recovery })
    const user = await open()
    vi.mocked(api.review).mockResolvedValueOnce({ recovery, queue: null })
    await user.click(button('설치 상태 다시 확인'))
    expect(screen.queryByRole('button', { name: /보류 해제/ })).toBeNull()
    expect(disabled(tile('반디집'))).toBe(true)
    expect(screen.getAllByText(running ? /설치 진행 중/ : /재부팅 필요/).length).toBeGreaterThan(0)
    expect(api.install).not.toHaveBeenCalled()
  },
)

it('HF4 keeps damaged journals fail-closed until a separately confirmed reset', async () => {
  const recovery = { items: [], error: '보류 기록 손상', resetToken: 'bad-record' }
  vi.mocked(api.startup).mockResolvedValueOnce({ ...protectedStartup, recovery })
  const user = await open()
  expect(disabled(tile('반디집')) && disabled(tile('카카오톡'))).toBe(true)
  expect(disabled(button('일괄 업데이트 0개'))).toBe(true)
  vi.mocked(api.review).mockResolvedValueOnce({ recovery, queue: null })
  await user.click(button('설치 상태 다시 확인'))
  await user.click(button('보류 기록 재설정'))
  expect(disabled(button('보류 해제 확인'))).toBe(true)
  await user.click(dialog().getByRole('checkbox'))
  vi.mocked(api.review).mockResolvedValueOnce(clearRecovery)
  await user.click(button('보류 해제 확인'))
  expect(api.review).toHaveBeenLastCalledWith('bad-record')
  expect(api.install).not.toHaveBeenCalled()
})

it.each([false, true])(
  'distinguishes timeout from cancellation and locks pending apps (remaining job %s)',
  async (remaining) => {
    const timedOut = {
      id: version.id,
      attempt: 1,
      phase: 'timedOut' as const,
      message: '30분이 경과했습니다. 설치 창과 설치 완료 여부를 확인하세요.',
      version: { ...version, installed: null, state: 'unknown' as const },
      reboot: false,
    }
    const stopped = {
      ...timedOut,
      id: 'Kakao.KakaoTalk',
      phase: 'stopped' as const,
      message: '앞선 설치 확인 전 중단',
      version: null,
    }
    const jobs = remaining ? [timedOut, stopped] : [timedOut]
    const queue: Queue = {
      ...firstBatch,
      blockedIds: [version.id],
      stopping: true,
      done: jobs.length,
      mode: 'ensure',
      jobs,
      log: jobs,
    }
    vi.mocked(api.install).mockResolvedValueOnce(queue)
    const user = await open()
    await user.click(tile('반디집'))
    if (remaining) await user.click(tile('카카오톡'))
    await user.click(button('선택 설치·업데이트'))
    await user.click(dialog().getByRole('checkbox'))
    await user.click(button('작업 시작'))
    expect(screen.getByRole('alert').textContent).toContain('반디집 설치 상태 확인 필요 · 30분')
    expect(screen.getByRole('alert').textContent).not.toContain('취소')
    expect(dialog().getByText(/앱을 닫아도 설치는 계속될 수 있습니다/)).toBeTruthy()
    expect(
      dialog()
        .getByText(/시간 초과 1/)
        .textContent?.includes('중단 1'),
    ).toBe(remaining)
    expect(dialog().queryByRole('button', { name: /재시도/ })).toBeNull()
    await user.click(dialog().getByText('닫기'))
    expect(disabled(tile('반디집'))).toBe(true)
    await user.click(button(/기본 필수/))
    expect(selected('반디집')).toBe(false)
    expect(selected('카카오톡')).toBe(true)
    vi.mocked(api.startup).mockResolvedValueOnce({ ...initial, queue })
    await user.click(button('전체 버전 확인'))
    expect(disabled(tile('반디집'))).toBe(true)
    expect(disabled(button('일괄 업데이트 0개'))).toBe(true)
    vi.mocked(api.startup).mockResolvedValueOnce({
      ...initial,
      queue: { ...queue, revision: 2, blockedIds: [] },
    })
    await user.click(button('전체 버전 확인'))
    expect(disabled(tile('반디집'))).toBe(false)
    expect(disabled(button('일괄 업데이트 1개'))).toBe(false)
    expect(api.install).toHaveBeenCalledTimes(1)
  },
)

it('asks about an unfinished installer before advising a reboot for an earlier app', async () => {
  const restart = {
    id: 'Kakao.KakaoTalk',
    attempt: 1,
    phase: 'unconfirmed' as const,
    message: '종료 코드 3010',
    version: null,
    reboot: true,
  }
  const timeout = {
    ...restart,
    id: version.id,
    phase: 'timedOut' as const,
    message: '30분이 경과했습니다. 설치 창과 설치 완료 여부를 확인하세요.',
    reboot: false,
  }
  const queue: Queue = {
    ...firstBatch,
    blockedIds: [restart.id, timeout.id],
    rebootRequired: true,
    mode: 'ensure',
    done: 2,
    stopping: true,
    jobs: [restart, timeout],
    log: [restart, timeout],
  }
  vi.mocked(api.install).mockResolvedValueOnce(queue)
  const user = await open()
  await user.click(tile('카카오톡'))
  await user.click(tile('반디집'))
  await user.click(button('선택 설치·업데이트'))
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(screen.getByRole('alert').textContent).toContain('반디집 설치 상태 확인 필요 · 30분')
  expect(dialog().getByText(/설치 창이 모두 닫힌 뒤/)).toBeTruthy()
  expect(dialog().getByText('재부팅 필요')).toBeTruthy()
  expect(dialog().queryByRole('button', { name: /재시도/ })).toBeNull()
})

it('keeps the original timeout but prioritizes a late reboot request until rechecked', async () => {
  const job = {
    id: version.id,
    attempt: 1,
    phase: 'timedOut' as const,
    message: '30분이 경과했습니다.',
    version: null,
    reboot: false,
  }
  const queue: Queue = {
    ...firstBatch,
    blockedIds: [version.id],
    mode: 'ensure',
    done: 1,
    stopping: true,
    jobs: [job],
    log: [job],
  }
  vi.mocked(api.startup).mockResolvedValueOnce({ ...initial, queue })
  const user = await open()
  const late = {
    ...queue,
    revision: 2,
    rebootRequired: true,
    jobs: [{ ...job, reboot: true, message: '시간 초과 후 재부팅 요청을 확인했습니다.' }],
    log: [{ ...job, message: job.message + '\n종료 코드 3010 (0x00000BC2)' }],
  }
  vi.mocked(api.startup).mockResolvedValueOnce({ ...initial, queue: late })
  await user.click(button('전체 버전 확인'))
  expect(disabled(tile('반디집'))).toBe(true)
  expect(disabled(button('일괄 업데이트 0개'))).toBe(true)
  await user.click(button('작업 내역'))
  expect(dialog().getByText(/반디집 재부팅 필요 · Windows/)).toBeTruthy()
  expect(dialog().getByText(/시간 초과 1/)).toBeTruthy()
  expect(dialog().queryByRole('button', { name: /재시도/ })).toBeNull()
  await user.click(dialog().getByText('작업 로그'))
  expect(dialog().getByText(/30분이 경과했습니다.*종료 코드 3010/)).toBeTruthy()
  expect(api.install).not.toHaveBeenCalled()
})

it('distinguishes a cancelled installer from timeout or a failed retry', async () => {
  const cancelled = {
    id: version.id,
    attempt: 1,
    phase: 'cancelled' as const,
    message: '사용자가 설치 창을 취소했습니다. 종료 코드 1602',
    version,
    reboot: false,
  }
  vi.mocked(api.install).mockResolvedValueOnce({
    ...firstBatch,
    mode: 'ensure',
    done: 1,
    stopping: false,
    jobs: [cancelled],
    log: [cancelled],
  })
  const user = await open()
  await user.click(tile('반디집'))
  await user.click(button('선택 설치·업데이트'))
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(dialog().getByText('사용자 취소 · 1개 취소')).toBeTruthy()
  expect(dialog().getByText('완료 0 · 실패 0 · 취소 1')).toBeTruthy()
  expect(dialog().queryByText(/시간 초과/)).toBeNull()
  expect(dialog().queryByRole('button', { name: /재시도/ })).toBeNull()
  expect(selected('반디집')).toBe(false)
  expect(disabled(tile('반디집'))).toBe(false)
})

it('never offers partial or late scan events as eligible updates after cancellation', async () => {
  const user = await open()
  let finish!: (apps: Availability[]) => void
  vi.mocked(api.scan).mockReturnValueOnce(
    new Promise<Availability[]>((resolve) => {
      finish = resolve
    }),
  )
  const publish = vi.mocked(on).mock.calls.find(([name]) => name === 'scan-progress')![1] as (sample: {
    done: number
    total: number
    item: Availability
  }) => void
  await user.click(button('전체 버전 확인'))
  await act(async () => publish({ done: 1, total: 7, item: version }))
  expect(tile('반디집').textContent).toContain('업데이트')
  await user.click(button('조회 취소'))
  expect(api.cancel).toHaveBeenCalledTimes(1)
  const kept = { ...version, id: 'Kakao.KakaoTalk' }
  await act(async () => finish([kept]))
  await act(async () => publish({ done: 2, total: 7, item: version }))
  expect(tile('반디집').textContent).not.toContain('업데이트')
  await user.click(button('일괄 업데이트 1개'))
  expect(dialog().getByText('카카오톡')).toBeTruthy()
  expect(dialog().queryByText('반디집')).toBeNull()
  expect(api.install).not.toHaveBeenCalled()
})

it('discards provisional updates when the version scan itself fails', async () => {
  const user = await open()
  let reject!: (reason: Error) => void
  vi.mocked(api.scan).mockReturnValueOnce(
    new Promise((_, fail) => {
      reject = fail
    }),
  )
  const publish = vi.mocked(on).mock.calls.find(([name]) => name === 'scan-progress')![1] as (sample: {
    done: number
    total: number
    item: Availability
  }) => void
  await user.click(button('전체 버전 확인'))
  await act(async () => publish({ done: 1, total: 7, item: version }))
  expect(tile('반디집').textContent).toContain('업데이트')
  await act(async () => reject(new Error('버전 조회 실패')))
  expect(screen.getByRole('alert').textContent).toContain('버전 조회 실패')
  expect(tile('반디집').textContent).not.toContain('업데이트')
  expect(screen.queryByRole('button', { name: /일괄 업데이트/ })).toBeNull()
  expect(api.install).not.toHaveBeenCalled()
})

it('ignores late progress while waiting for installer locks after a scan', async () => {
  const queue: Queue = {
    ...firstBatch,
    blockedIds: ['procexp'],
    mode: 'ensure',
    done: 1,
    stopping: true,
    jobs: [
      {
        id: 'procexp',
        attempt: 1,
        phase: 'unconfirmed',
        message: '확인 필요',
        version: null,
        reboot: false,
      },
    ],
    log: [],
  }
  vi.mocked(api.startup).mockResolvedValueOnce({ ...initial, queue })
  const user = await open()
  const kept = { ...version, id: 'Kakao.KakaoTalk' }
  vi.mocked(api.scan).mockResolvedValueOnce([kept])
  let finish!: (snapshot: Startup) => void
  vi.mocked(api.startup).mockReturnValueOnce(
    new Promise<Startup>((resolve) => {
      finish = resolve
    }),
  )
  const publish = vi.mocked(on).mock.calls.find(([name]) => name === 'scan-progress')![1] as (sample: {
    done: number
    total: number
    item: Availability
  }) => void
  await user.click(button('전체 버전 확인'))
  expect(api.startup).toHaveBeenCalledTimes(2)
  await act(async () => publish({ done: 2, total: 7, item: version }))
  await act(async () => finish({ ...initial, queue }))
  expect(tile('반디집').textContent).not.toContain('업데이트')
  await user.click(button('일괄 업데이트 1개'))
  expect(dialog().getByText('카카오톡')).toBeTruthy()
  expect(dialog().queryByText('반디집')).toBeNull()
  expect(api.install).not.toHaveBeenCalled()
})

it('keeps bulk updates separate from filtered selection and from individually checked apps', async () => {
  const updates = [
    'Bandisoft.Bandizip',
    'CPUID.CPU-Z',
    'Git.Git',
    'OBSProject.OBSStudio',
    'ieumoffice',
    'Example.Viewer',
  ]
  const user = await withTwoPacks(updates.map((id) => ({ ...version, id })))
  expect(button('업데이트 가능 6개')).toBeTruthy()
  expect(screen.getByText('개별 확인 4개')).toBeTruthy()
  const reviewBulk = async () => {
    await user.click(button('일괄 업데이트 2개'))
    expect(dialog().getByRole('heading').textContent).toBe('2개 앱 업데이트 확인')
    expect(dialog().getByText('반디집')).toBeTruthy()
    expect(dialog().getByText('CPU-Z')).toBeTruthy()
    for (const name of ['Git', 'OBS Studio', '이음오피스', '외부 앱'])
      expect(dialog().queryByText(name)).toBeNull()
    await user.click(button('취소'))
  }
  await reviewBulk()
  await user.click(button(/전문가 도구/))
  await reviewBulk()
  await user.click(tile('OBS Studio'))
  await user.click(tile('Git'))
  await user.click(tile('이음오피스'))
  await reviewBulk()
  await user.click(button(/전문가 도구/))
  await user.type(screen.getByLabelText('앱 검색'), 'cpu-z')
  expect(button('기본·점검 앱 선택 (+1)')).toBeTruthy()
  await reviewBulk()
  await user.selectOptions(screen.getByLabelText('상태'), 'missing')
  expect(disabled(button('표시된 업데이트 선택 (0)'))).toBe(true)
  await reviewBulk()
  await user.selectOptions(screen.getByLabelText('상태'), 'update')
  await user.click(button('표시된 업데이트 선택 (1)'))
  await user.click(button('선택 업데이트'))
  expect(dialog().getByRole('heading').textContent).toBe('1개 앱 업데이트 확인')
  expect(dialog().getByText('CPU-Z')).toBeTruthy()
  expect(dialog().queryByText('반디집')).toBeNull()
  expect(api.install).not.toHaveBeenCalled()
})

it('shows exactly two presets, the five essentials first and only their IDs in the confirmed queue', async () => {
  const user = await withTwoPacks()
  const quick = within(screen.getByRole('region', { name: '빠른 선택' }))
  expect(quick.getAllByRole('button')).toHaveLength(2)
  expect(quick.getByRole('button', { name: /기본 필수/ }).textContent).toContain('5개')
  expect(quick.getByRole('button', { name: /PC 점검/ }).textContent).toContain('5개')
  expect(
    screen
      .getAllByRole('checkbox')
      .slice(0, 5)
      .map((tile) => tile.getAttribute('aria-label')),
  ).toEqual(essentials.map(([, name]) => name))
  const ids = essentials.map(([id]) => id)
  vi.mocked(api.install).mockResolvedValue({
    ...firstBatch,
    mode: 'ensure',
    stopping: false,
    done: ids.length,
    log: [],
    jobs: ids.map((id) => ({
      id,
      attempt: 1,
      phase: 'succeeded',
      message: '완료',
      version: null,
      reboot: false,
    })),
  })
  await user.click(button(/전문가 도구/))
  await user.click(button(/기본 필수/))
  expect(essentials.every(([, name]) => selected(name))).toBe(true)
  expect(
    ['Git', '이음오피스', 'Process Explorer', 'Autoruns', 'OBS Studio', '외부 앱'].some(selected),
  ).toBe(false)
  expect(button(/개 선택/).textContent).toContain('5개 선택')
  await user.click(button('선택 설치·업데이트'))
  expect(dialog().getByRole('heading').textContent).toContain('5개 앱')
  expect(dialog().getAllByText('WinGet · NAVER.Whale')).toHaveLength(1)
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith(ids, 'ensure', false, undefined)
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
  await user.click(button('기본·점검 앱 선택 (+10)'))
  expect(screen.getAllByRole('checkbox', { checked: true })).toHaveLength(10)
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
  expect(basic.textContent).toContain('4개')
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
  expect(basic.textContent).toContain('5개')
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
    ...firstBatch,
    done: 1,
    log: [],
    mode: 'updates',
    stopping: false,
    jobs: [
      {
        id: whale.id,
        attempt: 1,
        phase: 'failed',
        message: 'WinGet 실패',
        version: whale,
        reboot: false,
      },
    ],
  })
  expect(tile('네이버 웨일').textContent).toContain('5.41.429.8')
  await user.click(button('표시된 업데이트 선택 (1)'))
  await user.click(button('선택 업데이트'))
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith([whale.id], 'updates', false, undefined)
  expect(api.tool).not.toHaveBeenCalled()
  await user.click(dialog().getByRole('button', { name: '웨일 공식 다운로드' }))
  expect(api.tool).toHaveBeenCalledExactlyOnceWith('whale')
  expect(api.install).toHaveBeenCalledTimes(1)
})

it('opens only the Bandizip page without selecting or running an app', async () => {
  const user = await withTwoPacks()
  const download = button('반디집 공식 다운로드')
  expect(download.title).toContain('kr.bandisoft.com')
  expect(screen.queryByRole('button', { name: '반디뷰 공식 다운로드' })).toBeNull()
  await user.click(download)
  expect(api.tool).toHaveBeenCalledExactlyOnceWith('bandizip')
  expect(selected('반디집')).toBe(false)
  expect(api.install).not.toHaveBeenCalled()
})

it('counts newer Bandizip as already installed in the four-app batch without offering a retry', async () => {
  const zip: Availability = {
    ...version,
    state: 'installed',
    installed: '8.03',
    latest: '8.02',
    note: '설치된 버전이 WinGet 등록 버전(8.02)보다 최신입니다. 업데이트를 생략합니다.',
  }
  const user = await withTwoPacks([zip])
  expect(within(tile('반디집')).getByText('설치됨')).toBeTruthy()
  expect(within(tile('반디집')).getByText('8.03')).toBeTruthy()
  expect(tile('반디집').title).toContain(zip.note)
  expect(button('업데이트 가능 0개')).toBeTruthy()
  expect(screen.queryByRole('button', { name: /일괄 업데이트/ })).toBeNull()
  await user.selectOptions(screen.getByLabelText('상태'), 'installed')
  expect(screen.getByRole('option', { name: '설치됨' })).toBeTruthy()
  expect(tile('반디집')).toBeTruthy()
  await user.click(button('미설치 · 업데이트만'))
  expect(screen.queryByRole('checkbox', { name: '반디집' })).toBeNull()
  await user.click(button('전체'))

  const targets = [essentials[0], ...diagnostics.slice(0, 3)]
  const jobs = targets.map(([id], index) => ({
    id,
    attempt: 1,
    reboot: false,
    phase: index ? ('succeeded' as const) : ('skipped' as const),
    message: index ? '설치 버전 확인 완료' : zip.note,
    version: index ? { ...version, id, state: 'current' as const, installed: '2' } : zip,
  }))
  vi.mocked(api.install).mockResolvedValueOnce({
    ...firstBatch,
    done: 4,
    mode: 'ensure',
    stopping: false,
    jobs,
    log: jobs,
  })
  for (const [, name] of targets) await user.click(tile(name))
  await user.click(button('선택 설치·업데이트'))
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(dialog().getByText('완료 3 · 실패 0 · 이미 설치됨 1')).toBeTruthy()
  expect(dialog().getByText(zip.note)).toBeTruthy()
  expect(dialog().queryByRole('button', { name: /재시도/ })).toBeNull()
  await user.click(button('작업 로그'))
  expect(screen.getByRole('log').textContent).toContain(zip.note)
  await user.click(dialog().getByText('닫기'))
  expect(selected('반디집')).toBe(false)
  expect(screen.queryByRole('button', { name: /재시도/ })).toBeNull()
})

it('keeps WinGet details and manual recovery in both history views after the next app succeeds', async () => {
  const zip: Availability = {
    ...version,
    id: 'Bandisoft.Bandizip',
    state: 'missing',
    installed: null,
    latest: '8.06',
  }
  const whale: Availability = {
    ...version,
    id: 'NAVER.Whale',
    state: 'current',
    installed: '5.41.429.8',
    latest: '5.41.429.8',
  }
  const user = await withTwoPacks([zip])
  const failed = {
    id: zip.id,
    attempt: 1,
    phase: 'failed' as const,
    manualDownload: true,
    message:
      'WinGet 설치 실패 · 종료 코드 0x8A150011 (-1978335215)\n설치 파일의 SHA-256이 WinGet 목록과 달라 실행을 차단했습니다.\nstdout · Installer hash does not match.\n공식 설치 파일 검증 실패 · Windows 디지털 서명 확인 실패',
  }
  const succeeded = {
    id: whale.id,
    attempt: 1,
    phase: 'succeeded' as const,
    message: '설치 버전 확인 완료',
  }
  vi.mocked(api.install).mockResolvedValueOnce({
    ...firstBatch,
    done: 2,
    stopping: false,
    mode: 'ensure',
    log: [failed, succeeded],
    jobs: [
      { ...failed, version: zip, reboot: false },
      { ...succeeded, version: whale, reboot: false },
    ],
  })
  await user.click(tile('반디집'))
  await user.click(tile('네이버 웨일'))
  await user.click(button('선택 설치·업데이트'))
  expect(screen.getByRole('dialog').textContent).toContain('WinGet 해시가 일치하지 않을 때만')
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith([zip.id, whale.id], 'ensure', false, undefined)
  expect(api.tool).not.toHaveBeenCalled()
  for (const tab of ['앱별 상태', '작업 로그']) {
    await user.click(dialog().getByRole('button', { name: tab }))
    const body = screen.getByRole('dialog').textContent
    expect(body).toContain('종료 코드 0x8A150011 (-1978335215)')
    expect(body).toContain('SHA-256')
    expect(body).toContain('stdout · Installer hash does not match.')
    expect(body).toContain('Windows 디지털 서명 확인 실패')
    expect(body).toContain('설치 버전 확인 완료')
    expect(dialog().queryByRole('button', { name: '웨일 공식 다운로드' })).toBeNull()
    await user.click(dialog().getByRole('button', { name: '반디집 공식 다운로드' }))
    expect(api.tool).toHaveBeenLastCalledWith('bandizip')
  }
  await user.click(dialog().getByText('닫기'))
  expect(tile('반디집').textContent).toContain('미설치')
  expect(selected('반디집')).toBe(true)
  expect(selected('네이버 웨일')).toBe(false)
  await user.click(button('작업 내역'))
  expect(screen.getByRole('dialog').textContent).toContain('0x8A150011')
  await user.click(dialog().getByRole('button', { name: '실패 1개 재시도' }))
  expect(dialog().getByText('반디집')).toBeTruthy()
  expect(dialog().queryByText('네이버 웨일')).toBeNull()
  expect(api.install).toHaveBeenCalledTimes(1)
})

it('records signed recovery without a second app confirmation or a manual link for unrelated failures', async () => {
  const zip = {
    id: 'Bandisoft.Bandizip',
    attempt: 1,
    phase: 'succeeded' as const,
    message: '설치 버전 확인 완료',
  }
  const kakao = {
    id: 'Kakao.KakaoTalk',
    attempt: 1,
    phase: 'denied' as const,
    message: '종료 코드 0x800704C7 · 관리자 승인 취소',
  }
  const user = await withTwoPacks()
  vi.mocked(api.install).mockResolvedValueOnce({
    ...firstBatch,
    done: 2,
    stopping: false,
    mode: 'ensure',
    log: [
      {
        id: zip.id,
        attempt: 1,
        phase: 'installing',
        message: 'WinGet 해시 불일치 → 공식 서명 검증 설치로 전환\n종료 코드 0x8A150011',
      },
      {
        id: zip.id,
        attempt: 1,
        phase: 'installing',
        message: '반디소프트 서명 확인 완료 · Bandizip 8.06 공식 설치 실행 중',
      },
      zip,
      kakao,
    ],
    jobs: [
      {
        ...zip,
        version: { ...version, id: zip.id, installed: '8.06', latest: '8.06', state: 'current' },
        reboot: false,
      },
      { ...kakao, version: null, reboot: false },
    ],
  })
  await user.click(tile('반디집'))
  await user.click(tile('카카오톡'))
  await user.click(button('선택 설치·업데이트'))
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith([zip.id, kakao.id], 'ensure', false, undefined)
  expect(dialog().getByText('권한 거부 1개 재시도')).toBeTruthy()
  expect(screen.getByRole('alert').textContent).toContain('관리자 승인 거부 또는 권한 부족')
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
  const data = { ...cardFixture, memo }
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
  await user.click(button('기본·점검 앱 선택 (+2)'))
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
  await user.click(button('기본·점검 앱 선택 (+0)'))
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
  await user.click(button('기본·점검 앱 선택 (+2)'))
  await user.click(button(/전문가 도구/))
  expect(screen.getAllByRole('checkbox', { name: 'OBS Studio' })).toHaveLength(1)
  expect(tile('OBS Studio').closest('#expert-list')).toBeTruthy()
  expect(selected('OBS Studio')).toBe(false)
  await user.click(button('기본·점검 앱 선택 (+0)'))
  expect(selected('OBS Studio')).toBe(false)
  await user.click(button('선택 해제'))
  await user.click(tile('OBS Studio'))
  await user.click(button('선택 설치·업데이트'))
  expect(dialog().getByText('WinGet · OBSProject.OBSStudio')).toBeTruthy()
  await user.click(button('취소'))
  await user.click(button('선택 해제'))
  await user.click(button('전체 버전 확인'))
  expect(api.scan).toHaveBeenCalledWith(expect.arrayContaining([obs.id]))
  expect(disabled(button('표시된 업데이트 선택 (0)'))).toBe(true)
  expect(selected('OBS Studio')).toBe(false)
  await user.click(tile('OBS Studio'))
  await user.click(button('표시된 업데이트 선택 (1)'))
  expect(selected('OBS Studio')).toBe(true)
  await user.click(button('선택 업데이트'))
  expect(dialog().getByText('OBS Studio')).toBeTruthy()
  expect(api.install).not.toHaveBeenCalled()
  vi.mocked(api.install).mockResolvedValue({
    ...firstBatch,
    done: 1,
    mode: 'updates',
    stopping: false,
    log: [],
    jobs: [
      {
        id: obs.id,
        attempt: 1,
        phase: 'succeeded',
        message: '설치 버전 확인 완료',
        reboot: false,
        version: { ...obs, state: 'current', installed: obs.latest },
      },
    ],
  })
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledWith([obs.id], 'updates', false, undefined)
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
    ...firstBatch,
    jobs: [{ id: version.id, attempt: 1, phase: 'skipped', message: '미설치', version, reboot: false }],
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
  await user.click(button('기본·점검 앱 선택 (+2)'))
  await user.click(button('표시된 업데이트 선택 (1)'))
  expect(selected('반디집')).toBe(true)
  expect(selected('카카오톡') || selected('이음오피스')).toBe(false)
  await user.click(button('선택 업데이트'))
  expect(screen.getByRole('dialog').textContent).toContain('1개 앱 업데이트 확인')
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledWith(['Bandisoft.Bandizip'], 'updates', false, undefined)
})

it('does not treat unscanned, current, installed or unavailable as actionable', async () => {
  const user = await open()
  await user.click(button('미설치 · 업데이트만'))
  expect(screen.queryAllByRole('checkbox')).toHaveLength(0)
  expect(api.scan).not.toHaveBeenCalled()
  expect(disabled(button('기본·점검 앱 선택 (+0)'))).toBe(true)
  expect(disabled(button('표시된 업데이트 선택 (0)'))).toBe(true)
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
  expect(disabled(button('일괄 업데이트 0개'))).toBe(true)
  expect(screen.getByText('개별 확인 3개')).toBeTruthy()
  await user.click(button(/전문가 도구/))
  expect(disabled(button('일괄 업데이트 0개'))).toBe(true)
  expect(disabled(button('표시된 업데이트 선택 (0)'))).toBe(true)
  await user.click(tile('Process Explorer'))
  await user.click(button('표시된 업데이트 선택 (1)'))
  await user.click(button('선택 업데이트'))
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
    ...firstBatch,
    blockedIds: ['ieumoffice'],
    done: 1,
    mode: 'ensure',
    stopping: false,
    log: [],
    jobs: [
      {
        id: 'ieumoffice',
        attempt: 1,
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
  expect(api.install).toHaveBeenCalledWith(['ieumoffice'], 'ensure', true, undefined)
  expect(disabled(tile('이음오피스'))).toBe(true)
  expect(screen.getByRole('alert').textContent).toContain('이음오피스 설치 여부 미확인')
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
  const brand = button('다하고래 정보 및 라이선스')
  expect(within(brand).getByText('v0.3.1 HF4')).toBeTruthy()
  await user.click(brand)
  const about = await screen.findByRole('dialog', { name: '다하고래 v0.3.1 HF4' })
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
    ...firstBatch,
    jobs: [
      { id: 'procexp', attempt: 1, phase: 'checking', message: '검증 중', version: null, reboot: false },
      { id: 'autoruns', attempt: 1, phase: 'queued', message: '대기 중', version: null, reboot: false },
    ],
    log: [{ id: 'procexp', attempt: 1, phase: 'checking', message: '검증 중' }],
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
  expect(api.install).toHaveBeenCalledWith(['procexp', 'autoruns'], 'ensure', false, undefined)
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
  await act(async () => publish({ ...progress, revision: 2, log: [...progress.log, entry] }))
  expect(list.scrollTop).toBe(300)
  list.scrollTop = 25
  fireEvent.scroll(list)
  height = 400
  await act(async () => publish({ ...progress, revision: 3, log: [...progress.log, entry, entry] }))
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
      revision: 5,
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

it('keeps the same six IDs update-only after clicking an inactive zero-add preset', async () => {
  const versions = mixedSix.map(([id]) => ({ ...version, id }))
  const user = await withTwoPacks(versions)
  vi.mocked(api.install).mockResolvedValueOnce({ ...sixApps(0, true), mode: 'updates' })
  await user.click(button('표시된 업데이트 선택 (6)'))
  expect(button('선택 업데이트')).toBeTruthy()
  const pack = button(/기본 필수/)
  expect(pack.getAttribute('aria-pressed')).toBe('false')
  expect(pack.textContent).toContain('0개')
  await user.click(pack)
  const afterClick = pack.getAttribute('aria-pressed')
  expect(mixedSix.every(([, name]) => selected(name))).toBe(true)
  const action = button(/^선택 (업데이트|설치·업데이트)$/)
  const label = action.textContent
  await user.click(action)
  const confirmation = screen.getByRole('dialog').textContent
  for (const [, name] of mixedSix) expect(dialog().getByText(name)).toBeTruthy()
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith(
    versions.map((v) => v.id),
    'updates',
    false,
    undefined,
  )
  expect(afterClick).toBe('false')
  expect(label).toBe('선택 업데이트')
  expect(confirmation).toContain('6개 앱 업데이트 확인')
  expect(confirmation).toContain('설치된 앱만 업데이트합니다.')
})

it('a partial preset keeps existing update-only IDs separate and still toggles off', async () => {
  const user = await withTwoPacks([version])
  await user.click(button('표시된 업데이트 선택 (1)'))
  const pack = button(/기본 필수/)
  await user.click(pack)
  expect(pack.getAttribute('aria-pressed')).toBe('true')
  await user.click(button('선택 설치·업데이트 (4)'))
  for (const [, name] of essentials.slice(1)) expect(dialog().getByText(name)).toBeTruthy()
  expect(dialog().queryByText('반디집')).toBeNull()
  await user.click(button('취소'))
  await user.click(button('업데이트 전용 (1)'))
  expect(dialog().getByText('반디집')).toBeTruthy()
  expect(screen.getByRole('dialog').textContent).toContain('1개 앱 업데이트 확인')
  await user.click(button('취소'))
  await user.click(pack)
  expect(pack.getAttribute('aria-pressed')).toBe('false')
  expect(screen.getAllByRole('checkbox', { checked: true })).toEqual([tile('반디집')])
  expect(button('선택 업데이트')).toBeTruthy()
  expect(api.install).not.toHaveBeenCalled()
})

const failedUpdate: Queue = {
  ...firstBatch,
  done: 1,
  mode: 'updates',
  stopping: false,
  log: [{ id: version.id, attempt: 1, phase: 'failed', message: '조회 오류' }],
  jobs: [{ id: version.id, attempt: 1, phase: 'failed', message: '조회 오류', version, reboot: false }],
}
const skippedUpdate: Queue['jobs'][number] = {
  id: version.id,
  attempt: 1,
  phase: 'skipped',
  message: '설치되지 않아 업데이트에서 제외했습니다.',
  version: { ...version, state: 'missing', installed: null },
  reboot: false,
}

async function failBulkUpdateWithManualKakao() {
  vi.mocked(api.startup).mockResolvedValue({ ...initial, availability: [version] })
  vi.mocked(api.install).mockResolvedValueOnce(failedUpdate)
  const user = await open()
  await user.click(tile('카카오톡'))
  await user.click(button('일괄 업데이트 1개'))
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  await screen.findByRole('button', { name: /실패 1개 재시도/ })
  await user.click(dialog().getByText('닫기'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith([version.id], 'updates', false, undefined)
  expect(selected('카카오톡')).toBe(true)
  expect(selected('반디집')).toBe(true)
  return user
}

it('keeps a pending manual install separate from the failed bulk update with both checked', async () => {
  const user = await failBulkUpdateWithManualKakao()
  const kakao = 'Kakao.KakaoTalk'
  const installed: Queue = {
    ...firstBatch,
    batchId: 2,
    done: 1,
    mode: 'ensure',
    stopping: false,
    log: [],
    jobs: [
      {
        id: kakao,
        attempt: 1,
        phase: 'succeeded',
        message: '설치 완료',
        version: { ...version, id: kakao, state: 'current', installed: '2' },
        reboot: true,
      },
    ],
    rebootRequired: true,
  }
  vi.mocked(api.install)
    .mockResolvedValueOnce(installed)
    .mockResolvedValueOnce({
      ...failedUpdate,
      batchId: 3,
      jobs: [skippedUpdate],
      log: [skippedUpdate],
      rebootRequired: true,
    })
  // Reach the IPC assertion even if a regression merges both actions again.
  const action = button(/^선택 설치·업데이트/)
  const label = action.textContent
  await user.click(action)
  const confirmation = screen.getByRole('dialog').textContent
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(vi.mocked(api.install).mock.calls).toEqual([
    [[version.id], 'updates', false, undefined],
    [[kakao], 'ensure', false, undefined],
  ])
  expect(label).toBe('선택 설치·업데이트 (1)')
  expect(confirmation).toContain('1개 앱 설치·업데이트 확인')
  expect(confirmation).toContain('카카오톡')
  expect(confirmation).not.toContain('반디집')
  await user.click(dialog().getByText('닫기'))
  expect(selected('카카오톡')).toBe(false)
  expect(selected('반디집')).toBe(true)
  await user.click(button('선택 업데이트'))
  expect(dialog().getByText('반디집')).toBeTruthy()
  expect(dialog().queryByText('카카오톡')).toBeNull()
  expect(screen.getByRole('dialog').textContent).toContain('설치된 앱만 업데이트합니다.')
  expect(api.install).toHaveBeenCalledTimes(2)
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenNthCalledWith(3, [version.id], 'updates', false, undefined)
  expect(dialog().getByText(skippedUpdate.message)).toBeTruthy()
  await user.selectOptions(screen.getByLabelText('설치 작업 선택'), '1')
  await user.click(button('작업 로그'))
  expect(screen.getByRole('log').textContent).toContain('조회 오류')
  await user.click(dialog().getByText('닫기'))
  expect(screen.getByText('재부팅 필요')).toBeTruthy()
  expect(selected('반디집')).toBe(false)
})

it('keeps the two intents separate when cancelling then retrying the update first', async () => {
  const user = await failBulkUpdateWithManualKakao()
  let finish!: (queue: Queue) => void
  vi.mocked(api.install).mockReturnValueOnce(
    new Promise<Queue>((resolve) => {
      finish = resolve
    }),
  )
  await user.click(button('업데이트 전용 재시도 (1)'))
  expect(dialog().getByText('반디집')).toBeTruthy()
  expect(dialog().queryByText('카카오톡')).toBeNull()
  expect(screen.getByRole('dialog').textContent).toContain('설치된 앱만 업데이트합니다.')
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('취소'))
  expect(api.install).toHaveBeenCalledTimes(1)
  expect(selected('카카오톡')).toBe(true)
  expect(selected('반디집')).toBe(true)
  await user.click(button('업데이트 전용 재시도 (1)'))
  expect(disabled(button('작업 시작'))).toBe(true)
  await user.click(dialog().getByRole('checkbox'))
  await user.dblClick(button('작업 시작'))
  expect(vi.mocked(api.install).mock.calls).toEqual([
    [[version.id], 'updates', false, undefined],
    [[version.id], 'updates', false, 1],
  ])
  expect(disabled(tile('카카오톡'))).toBe(true)
  expect(screen.queryByRole('button', { name: /선택 설치·업데이트/ })).toBeNull()
  const skipped = { ...skippedUpdate, attempt: 2 }
  await act(async () =>
    finish({
      ...failedUpdate,
      revision: 2,
      retries: 1,
      jobs: [skipped],
      log: [...failedUpdate.log, skipped],
    }),
  )
  await user.click(button('작업 로그'))
  expect(screen.getByRole('log').textContent).toContain('조회 오류')
  expect(screen.getByRole('log').textContent).toContain(skipped.message)
  await user.click(dialog().getByText('닫기'))
  expect(selected('반디집')).toBe(false)
  expect(selected('카카오톡')).toBe(true)
  expect(api.install).toHaveBeenCalledTimes(2)
  await user.click(button('선택 설치·업데이트'))
  expect(dialog().getByText('카카오톡')).toBeTruthy()
  expect(dialog().queryByText('반디집')).toBeNull()
  expect(disabled(button('작업 시작'))).toBe(true)
})

it('retains update-only retry mode for failed bulk updates after deselecting unrelated apps', async () => {
  const user = await failBulkUpdateWithManualKakao()
  vi.mocked(api.install)
    .mockResolvedValueOnce({ ...failedUpdate, revision: 2, retries: 1 })
    .mockResolvedValueOnce({ ...failedUpdate, batchId: 2, mode: 'ensure' })
  await user.click(tile('카카오톡'))
  await user.click(button('선택 항목 재시도'))
  expect(screen.getByRole('dialog').textContent).toContain('1개 앱 업데이트 확인')
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenLastCalledWith(['Bandisoft.Bandizip'], 'updates', false, 1)
  await user.click(dialog().getByText('닫기'))

  // Toggling another app on and off after choosing visible updates preserves update-only mode,
  // while manually deselecting and reselecting the app switches to ensure mode.
  await user.click(button('표시된 업데이트 선택 (1)'))
  await user.click(tile('카카오톡'))
  expect(button('선택 설치·업데이트 (1)').title).toBe('카카오톡')
  expect(button('업데이트 전용 재시도 (1)').title).toBe('반디집')
  await user.click(tile('카카오톡'))
  expect(button('선택 항목 재시도')).toBeTruthy()
  await user.click(tile('반디집'))
  await user.click(tile('반디집'))
  await user.click(button('선택 설치·업데이트'))
  expect(screen.getByRole('dialog').textContent).toContain('1개 앱 설치·업데이트 확인')
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenLastCalledWith([version.id], 'ensure', false, undefined)
})

it('excludes reboot-before-install failures from immediate retry and labels remaining denied retry accurately', async () => {
  const queue: Queue = {
    ...firstBatch,
    blockedIds: [version.id],
    rebootRequired: true,
    mode: 'ensure',
    done: 2,
    stopping: false,
    jobs: [
      {
        id: version.id,
        attempt: 1,
        phase: 'failed',
        message: 'Windows를 다시 시작한 뒤 설치하세요.',
        version,
        reboot: true,
      },
      {
        id: 'Kakao.KakaoTalk',
        attempt: 1,
        phase: 'denied',
        message: '관리자 승인 취소',
        version: null,
        reboot: false,
      },
    ],
    log: [],
  }
  vi.mocked(api.install).mockResolvedValueOnce(queue)
  const user = await open()
  await user.click(tile('반디집'))
  await user.click(tile('카카오톡'))
  await user.click(button('선택 설치·업데이트'))
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  await user.click(dialog().getByRole('button', { name: '권한 거부 1개 재시도' }))
  expect(dialog().getByText('카카오톡')).toBeTruthy()
  expect(dialog().queryByText('반디집')).toBeNull()
  await user.click(button('취소'))
  expect(disabled(tile('반디집'))).toBe(true)
  expect(selected('반디집')).toBe(false)
  expect(selected('카카오톡')).toBe(true)
})

it('retains finish setting opt-outs and restore point choice across PC detection', async () => {
  const user = await open()
  await user.click(button('안전 마무리'))
  const preset = () => screen.getByRole('checkbox', { name: '파일 확장자 표시' }) as HTMLInputElement
  const point = () =>
    screen.getByRole('checkbox', { name: /적용 전 Windows 복원 지점 생성/ }) as HTMLInputElement
  await waitFor(() => expect(preset().checked).toBe(true))
  await user.click(preset())
  await user.click(point())
  expect(preset().checked).toBe(false)
  expect(point().checked).toBe(false)
  await user.click(button('사양 · 자동 검수'))
  await user.click(button('내 PC 감지'))
  await screen.findByText('60 Hz')
  await user.click(button('안전 마무리'))
  expect(preset().checked).toBe(false)
  expect(point().checked).toBe(false)
  expect(api.presets).toHaveBeenCalledTimes(1)
  expect(api.apply).not.toHaveBeenCalled()
})

it('expands expert tools when viewing lookup issues affecting only an expert app', async () => {
  vi.mocked(api.startup).mockResolvedValue({
    ...initial,
    availability: [{ ...version, id: 'OBSProject.OBSStudio', state: 'unknown', note: 'OBS 조회 실패' }],
  })
  const user = await open()
  expect(button(/전문가 도구/).getAttribute('aria-expanded')).toBe('false')
  expect(button(/전문가 도구/).textContent).toContain('확인 필요 1개')
  await user.click(button('확인 필요 1개'))
  expect(button(/전문가 도구/).getAttribute('aria-expanded')).toBe('true')
  expect(tile('OBS Studio')).toBeTruthy()
  expect(screen.getByText('OBS 조회 실패')).toBeTruthy()

  // Selecting '확인 필요' from the status dropdown also expands expert tools when collapsed.
  await user.click(button('전체'))
  await user.click(button(/전문가 도구/))
  expect(button(/전문가 도구/).getAttribute('aria-expanded')).toBe('false')
  await user.selectOptions(screen.getByLabelText('상태'), 'issues')
  expect(button(/전문가 도구/).getAttribute('aria-expanded')).toBe('true')
  expect(tile('OBS Studio')).toBeTruthy()
  expect(screen.getByText('OBS 조회 실패')).toBeTruthy()

  // Clicking the selected counter clears an unrelated search and still reveals a selected expert app.
  await user.click(tile('OBS Studio'))
  await user.click(button('전체'))
  await user.click(button(/전문가 도구/))
  await user.type(screen.getByLabelText('앱 검색'), '반디집')
  await user.click(button(/개 선택/))
  expect(button(/전문가 도구/).getAttribute('aria-expanded')).toBe('true')
  expect(selected('OBS Studio')).toBe(true)
})

it('does not trigger a background driver lookup after switching tabs during fallback detection', async () => {
  vi.mocked(api.lookupDrivers).mockRejectedValueOnce('조회 실패')
  let finish!: (value: Inspection) => void
  vi.mocked(api.detect).mockReturnValueOnce(
    new Promise((resolve) => {
      finish = resolve
    }),
  )
  const user = await open()
  await user.click(button('GPU 드라이버'))
  await user.click(dialog().getByRole('button', { name: '내 PC 감지' }))
  await user.click(button('사양 · 자동 검수'))
  await act(async () => finish(inspection))
  expect(api.lookupDrivers).toHaveBeenCalledTimes(1)
  expect(api.driver).not.toHaveBeenCalled()
})

it('keeps the active search and update-only selection when a preset adds nothing', async () => {
  const user = await withTwoPacks(essentials.map(([id]) => ({ ...version, id })))
  await user.click(button('표시된 업데이트 선택 (5)'))
  const search = screen.getByLabelText('앱 검색') as HTMLInputElement
  await user.type(search, 'Steam')
  expect(search.value).toBe('Steam')
  const pack = button(/기본 필수/)
  expect(pack.textContent).toContain('0개')
  expect(pack.getAttribute('aria-pressed')).toBe('false')
  await user.click(pack)
  expect(search.value).toBe('Steam')
  await user.click(button('선택 업데이트'))
  expect(screen.getByRole('dialog').textContent).toContain('5개 앱 업데이트 확인')
  expect(api.install).not.toHaveBeenCalled()
})

it('keeps update-only intent at execution after removing one app from a preset', async () => {
  const user = await withTwoPacks([version])
  await user.click(button('표시된 업데이트 선택 (1)'))
  await user.click(button(/기본 필수/))
  await user.click(tile('Steam'))
  expect(button('선택 설치·업데이트 (3)')).toBeTruthy()
  await user.click(button('업데이트 전용 (1)'))
  expect(dialog().getByText('반디집')).toBeTruthy()
  expect(dialog().queryByText('카카오톡')).toBeNull()
  vi.mocked(api.install).mockResolvedValueOnce(failedUpdate)
  await user.click(dialog().getByRole('checkbox'))
  await user.click(button('작업 시작'))
  expect(api.install).toHaveBeenCalledExactlyOnceWith(
    ['Bandisoft.Bandizip'],
    'updates',
    false,
    undefined,
  )
  await user.click(dialog().getByText('닫기'))
  expect(button('업데이트 전용 재시도 (1)')).toBeTruthy()
  expect(button('선택 설치·업데이트 (3)')).toBeTruthy()
  expect(selected('Steam')).toBe(false)
})
