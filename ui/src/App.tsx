import { lazy, Suspense, useEffect, useState, type ReactNode } from 'react'
import {
  AppWindow,
  CheckCircle2,
  CircleAlert,
  ContactRound,
  LayoutGrid,
  Monitor,
  MonitorCheck,
  Moon,
  ShieldCheck,
  Sun,
  X,
} from 'lucide-react'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import '@fontsource-variable/pretendard/index.css'
import mark from '../../assets/icon.svg'
import { useDesktop, type Desktop } from './controller'
import { displayVersion, type Tab, type Theme } from './model'
import { UtilityCenter } from './UtilityCenter'
import { InspectionTab } from './Inspection'
import { Finish } from './Finish'
import { Shipping } from './Shipping'
import { Spinner } from './shared'
import './styles.css'

const About = lazy(() => import('./About'))
const tabs = [
  ['inspect', MonitorCheck, '사양 · 자동 검수'],
  ['apps', LayoutGrid, '유틸리티 센터'],
  ['finish', ShieldCheck, '안전 마무리'],
  ['card', ContactRound, '출고 카드'],
] as const

function Sidebar({ d }: { d: Desktop }) {
  const [about, setAbout] = useState(false)
  const [theme, setTheme] = useState<Theme>(() => {
    const saved = localStorage.getItem('theme')
    return saved === 'dark' || saved === 'light' ? saved : 'system'
  })
  useEffect(() => {
    document.documentElement.dataset.theme = theme
    localStorage.setItem('theme', theme)
    if (isTauri())
      void getCurrentWindow()
        .setTheme(theme === 'system' ? null : theme)
        .catch(() => {})
  }, [theme])
  const status = d.busy === 'detect' ? '감지 중' : d.inspection ? '감지 완료' : '감지 전'
  const cpu = d.inspection?.report.parts.find((p) => p.kind === 'cpu')?.facts[0]?.value
  return (
    <aside className="sidebar">
      <button
        className="brand"
        title="다하고래 정보 및 라이선스"
        aria-label="다하고래 정보 및 라이선스"
        onClick={() => setAbout(true)}
      >
        <img src={mark} alt="" />
        <span>다하고래</span>
        <small>v{displayVersion}</small>
      </button>
      {about && (
        <Suspense>
          <About d={d} close={() => setAbout(false)} />
        </Suspense>
      )}
      <nav aria-label="작업 메뉴">
        {tabs.map(([id, Icon, text]) => (
          <button
            key={id}
            aria-current={d.tab === id ? 'page' : undefined}
            className={d.tab === id ? 'active' : ''}
            onClick={() => d.setTab(id)}
          >
            <Icon size={19} aria-hidden />
            <span>{text}</span>
            {((id === 'apps' && ['queue', 'scan'].includes(d.busy ?? '')) ||
              (id === 'finish' && d.busy === 'finish') ||
              (id === 'inspect' && d.busy === 'detect')) && <Spinner />}
          </button>
        ))}
      </nav>
      <div className="sidebar-footer">
        <button
          className="machine"
          onClick={() => d.setTab('inspect')}
          title={cpu ?? '사양 · 자동 검수로 이동'}
        >
          <span className="machine-icon">
            <AppWindow size={18} />
          </span>
          <span>
            <b>내 PC · {status}</b>
            <small>{cpu ?? (d.startup?.elevated ? '관리자 권한' : '일반 권한')}</small>
          </span>
        </button>
        <div className="themes" role="group" aria-label="화면 테마">
          {(
            [
              ['system', '시스템', Monitor],
              ['light', '라이트', Sun],
              ['dark', '다크', Moon],
            ] as const
          ).map(([id, label, Icon]) => (
            <button
              key={id}
              aria-label={label + ' 모드'}
              title={label + ' 모드'}
              aria-pressed={theme === id}
              onClick={() => setTheme(id)}
            >
              <Icon size={16} />
            </button>
          ))}
        </div>
      </div>
    </aside>
  )
}
function Panel({ id, current, children }: { id: Tab; current: Tab; children: ReactNode }) {
  return (
    <section
      className={`page page-${id}`}
      aria-label={tabs.find((t) => t[0] === id)?.[2]}
      hidden={id !== current}
    >
      {children}
    </section>
  )
}
export function App() {
  const d = useDesktop()
  if (d.fatal)
    return (
      <div className="boot">
        <img src={mark} alt="" />
        <h2>다하고래를 시작하지 못했습니다.</h2>
        <p>Windows용 다하고래 앱에서 다시 열어 주세요.</p>
        <code>{d.fatal}</code>
        <button className="btn" onClick={() => location.reload()}>
          다시 시도
        </button>
      </div>
    )
  if (!d.startup)
    return (
      <div className="boot">
        <img alt="다하고래" src={mark} />
        <Spinner />
      </div>
    )
  return (
    <div className="shell">
      <Sidebar d={d} />
      <main>
        <Panel id="inspect" current={d.tab}>
          <InspectionTab d={d} />
        </Panel>
        <Panel id="apps" current={d.tab}>
          <UtilityCenter d={d} />
        </Panel>
        <Panel id="finish" current={d.tab}>
          <Finish d={d} />
        </Panel>
        <Panel id="card" current={d.tab}>
          <Shipping d={d} key={d.inspection?.generation ?? 0} />
        </Panel>
      </main>
      {d.notice && (
        <div
          role={d.notice.error ? 'alert' : 'status'}
          className={`toast ${d.notice.error ? 'error' : ''}`}
        >
          {d.notice.error ? <CircleAlert size={19} /> : <CheckCircle2 size={19} />}
          <span>{d.notice.text}</span>
          <button className="icon-btn" aria-label="알림 닫기" onClick={() => d.setNotice(null)}>
            <X size={15} />
          </button>
        </div>
      )}
    </div>
  )
}
