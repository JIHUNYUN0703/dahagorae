// Standalone documentation renderer. This entry is never imported by the app.
import { mockIPC, mockWindows } from '@tauri-apps/api/mocks'
import { createRoot } from 'react-dom/client'
import { App } from '../src/App'
import type { Card, Queue, Startup } from '../src/model'
import { drawCard } from '../src/cardImage'
import { longCard } from './stressCard'

const { card, startup }: { card: Card; startup: Startup } = JSON.parse(
  document.getElementById('input')!.textContent!,
)
const scene = location.hash.slice(1)

function exampleQueue(): Queue {
  const jobs = startup.catalog
    .filter((app) => app.packs.includes('기본'))
    .map(({ id }, i, apps) => ({
      id,
      attempt: i === apps.length - 1 ? 2 : 1,
      version: null,
      phase: 'succeeded' as const,
      reboot: i === 0,
      message: i === 0 ? '완료 · 재부팅 필요' : '설치 버전 확인 완료',
    }))
  const retried = jobs[jobs.length - 1]
  return {
    batchId: 1,
    revision: 28,
    retries: 1,
    jobs,
    log: [
      ...jobs.slice(0, -1),
      {
        id: retried.id,
        attempt: 1,
        phase: 'failed',
        message: '다운로드 연결이 끊겼습니다. 네트워크 연결을 확인하세요.',
      },
      { id: retried.id, attempt: 2, phase: 'checking', message: '설치 여부와 최신 버전 확인 중' },
      { id: retried.id, attempt: 2, phase: 'installing', message: '설치 중' },
      retried,
    ],
    mode: 'ensure',
    done: jobs.length,
    stopping: false,
    rebootRequired: true,
    blockedIds: [],
  }
}

function output(value: unknown) {
  const result = document.createElement('pre')
  result.id = 'result'
  result.textContent = JSON.stringify(value)
  document.body.replaceChildren(result)
}
async function render() {
  if (scene === 'cards') {
    document.documentElement.dataset.theme = 'light'
    const normal = await drawCard(card)
    const long = await drawCard(longCard(card))
    document.documentElement.dataset.theme = 'dark'
    output({
      normal,
      long,
      same: normal === (await drawCard(card)) && long === (await drawCard(longCard(card))),
    })
    return
  }
  const dark = scene === 'inspection' || scene === 'history' || scene === 'terms' || scene === 'unlinked'
  localStorage.setItem('theme', dark ? 'dark' : 'light')
  if (scene !== 'inspection' && scene !== 'shipping') startup.inspection = null
  if (scene === 'history') startup.queue = exampleQueue()
  if (scene === 'unlinked' || scene === 'recovery') {
    const id = 'Kakao.KakaoTalk'
    const note =
      'Windows에 설치되어 있습니다. WinGet에서 동일한 패키지를 확인하지 못해 업데이트를 생략합니다. 앱 자체 업데이트를 확인하거나 전체 버전을 다시 조회하세요.'
    const entry = { id, state: 'unlinked' as const, installed: null, latest: '26.0', note }
    startup.availability = [entry]
    if (scene === 'unlinked') {
      const q = exampleQueue()
      q.retries = 0
      q.rebootRequired = false
      q.jobs = q.jobs.map((job) =>
        job.id === id
          ? { ...job, phase: 'updateCheck', version: entry, message: note }
          : { ...job, attempt: 1, reboot: false, message: '설치 버전 확인 완료' },
      )
      q.log = [...q.jobs]
      startup.queue = q
    } else {
      startup.recovery = {
        error: null,
        resetToken: null,
        items: [
          {
            id: 'Bandisoft.Bandizip',
            running: false,
            installed: '8.01',
            reboot: false,
            exitUnconfirmed: false,
            releaseToken: 'mock',
          },
        ],
      }
    }
  }
  mockWindows('main')
  mockIPC(
    (cmd) => {
      if (cmd === 'bootstrap') return startup
      if (cmd === 'shipping_card' && scene === 'shipping') return { ...card, memo: null }
      if (cmd === 'plugin:window|set_theme') return
      throw new Error('Unexpected command ' + cmd)
    },
    { shouldMockEvents: true },
  )
  createRoot(document.getElementById('root')!).render(<App />)
  async function click(text: string) {
    for (let i = 0; i < 60; i++) {
      const button = Array.from(document.querySelectorAll('button')).find(
        (b) => b.getClientRects().length && b.textContent?.includes(text),
      )
      if (button) {
        button.click()
        return
      }
      await new Promise((resolve) => setTimeout(resolve, 20))
    }
    throw new Error('Missing control ' + text)
  }
  if (scene === 'history') {
    await click('작업 내역')
    await click('작업 로그')
  } else if (scene === 'unlinked') {
    await click('작업 내역')
  } else if (scene === 'shipping') {
    await click('출고 카드')
    const preview = () => document.querySelector<HTMLImageElement>('.shipping-image')
    for (let i = 0; i < 100 && !preview()?.complete; i++)
      await new Promise((resolve) => setTimeout(resolve, 20))
    const image = preview()
    if (!image?.complete || !image.naturalWidth || !image.src.startsWith('data:image/png;base64,'))
      throw new Error('Missing PNG preview')
  } else if (scene === 'terms' || scene === 'diagnostics') {
    await click(scene === 'terms' ? '기본 필수' : 'PC 점검')
    await click('선택 설치·업데이트')
  } else await click(scene === 'inspection' ? '사양 · 자동 검수' : '기본 필수')
  await new Promise((resolve) => setTimeout(resolve, 100))
  await document.fonts.ready
  const badge = document.querySelector<HTMLElement>('.brand small')!
  const sidebar = document.querySelector<HTMLElement>('.sidebar')!
  if (
    badge.textContent !== 'v' + card.version ||
    badge.getBoundingClientRect().right > sidebar.getBoundingClientRect().right
  )
    throw new Error('Missing or clipped version badge')
  const panel = document.querySelector<HTMLElement>('main > section:not([hidden])')!
  if (scene === 'utility' || scene === 'diagnostics') {
    const monitor = panel.querySelector('.app-tile[aria-label="HWMonitor Free"]')
    if (!monitor || panel.textContent?.includes('HWiNFO')) throw new Error('Wrong monitor in catalog')
    if (startup.catalog.length !== 15 || startup.catalog.some((app) => app.id === 'Bandisoft.BandiView'))
      throw new Error('Unexpected built-in catalog')
  }
  if (scene === 'terms' || scene === 'diagnostics') {
    const dialog = panel.querySelector('dialog[open]')
    if (
      dialog?.querySelectorAll('.utility-terms button').length !== 5 ||
      !dialog.querySelector('footer button.primary:disabled') ||
      !dialog.textContent?.includes(scene === 'terms' ? '개인·비상업적' : 'CPUID.HWMonitor')
    )
      throw new Error('Missing license guidance or initial consent gate')
  }
  if (
    scene === 'recovery' &&
    (!panel.querySelector('.app-tile[aria-label="반디집"]:disabled') ||
      !panel.textContent?.includes('설치 상태 다시 확인') ||
      !panel.textContent?.includes('확인한 버전 8.01'))
  )
    throw new Error('Missing recovered hold')
  const expected =
    scene === 'unlinked'
      ? '완료 4 · 실패 0 · 설치됨 · 업데이트 확인 필요 1'
      : scene === 'recovery'
        ? '4개 선택'
        : scene === 'history'
          ? '재시도 1회'
          : scene === 'inspection' || scene === 'shipping'
            ? card.assessment.components[0].message
            : '5개 선택'
  if (!panel.textContent?.includes(expected)) throw new Error('Missing sample content ' + expected)
  const overflows = Array.from(
    document.querySelectorAll<HTMLElement>(
      'main > section:not([hidden]), .page-content, .action-bar, .heading, .brand, .job-summary, .check-row, .bulk-select, .verdict-header, .modal-inner, .batch-tools, .pack-grid, .shipping-layout, .copy-actions, .queue-log, .review-list, .review-row, .utility-terms, .install-recovery, .badge.updateCheck, .state.unlinked',
    ),
  )
    .filter((el) => el.clientWidth > 0 && el.scrollWidth > el.clientWidth + 1)
    .map((el) => el.className + ' ' + el.scrollWidth + '/' + el.clientWidth)
  document.documentElement.dataset.qa = overflows.length ? overflows.join(',') : 'pass'
}
void render().catch((e) => output({ error: String(e) }))
