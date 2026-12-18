import { useRef, useState } from 'react'
import {
  Check,
  ChevronDown,
  ChevronRight,
  Download,
  ExternalLink,
  FolderOpen,
  History,
  ListChecks,
  PackageCheck,
  Plus,
  RefreshCw,
  Search,
  ShieldCheck,
  Sparkles,
  Stethoscope,
  Wrench,
  X,
} from 'lucide-react'
import type { Desktop } from './controller'
import { api } from './bridge'
import {
  byId,
  filterApps,
  officialDownload,
  whaleId,
  sourceLabel,
  toolLabel,
  type App,
  type Availability,
  type Mode,
} from './model'
import { addApps, packStatus, removeApps, togglePack, type Selection } from './appSelection'
import { AppIcon, AppSymbol, CheckMark, Heading, Progress, Select, Spinner } from './shared'
import { BatchConfirm, QueueDrawer, type Batch } from './UtilityQueue'
import { packageName, Versions } from './UtilityVersion'
import { DriverButton } from './DriverButton'

const packs = [
  ['기본', '기본 필수', Sparkles],
  ['점검', 'PC 점검', Stethoscope],
] as const
const filters = [
  ['', '상세 상태'],
  ['selected', '선택한 앱'],
  ['update', '업데이트'],
  ['missing', '미설치'],
  ['current', '최신'],
  ['installed', '지정 버전 이상'],
  ['issues', '확인 필요'],
  ['portable', '포터블'],
] as const

function GraphicsCard() {
  return (
    <svg className="gpu-art" viewBox="0 0 184 86" fill="none" aria-hidden>
      <g stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
        <path d="M5 9h10v68m0-52H9v13h6m0 9H9v12h6m24 9v8h37v-8m6 0v8h49v-8" />
        <path d="M16 17h11l6-6h124l13 11v35l-12 11H16z" fill="currentColor" fillOpacity=".08" />
        <path d="M21 23h9l6-6h29M110 62h40l13-11v-8M73 18l14 15v12L74 59m22-42h12m-5 44H93" />
        {[54, 125].map((cx) => (
          <g key={cx} transform={`translate(${cx} 39.5)`}>
            <circle r="23" />
            <circle r="5" fill="currentColor" fillOpacity=".25" />
            {Array.from({ length: 8 }, (_, i) => (
              <path
                key={i}
                transform={`rotate(${45 * i})`}
                d="M0-7Q-1-14 7-18L12-15Q5-13 2-7Z"
                strokeWidth="1"
                fill="currentColor"
                fillOpacity=".45"
              />
            ))}
          </g>
        ))}
      </g>
    </svg>
  )
}

function AppTile({
  app,
  selected,
  version,
  onClick,
  disabled,
  showNote,
  openTool,
}: {
  app: App
  showNote: boolean
  selected: boolean
  version?: Availability
  onClick: () => void
  disabled: boolean
  openTool: Desktop['openTool']
}) {
  const download = officialDownload(app.id)
  const site = app.section === 'office' ? 'ieumOffice' : download?.tool
  const tile = (
    <button
      type="button"
      role="checkbox"
      aria-label={app.name}
      aria-checked={selected}
      onClick={onClick}
      disabled={disabled}
      title={`${sourceLabel[app.source]} · ${packageName(app, version)}${version ? '\n' + version.note : ''}`}
      className="app-tile"
    >
      {!site && <AppIcon app={app} />}
      <span className="tile-text">
        <strong>
          {app.name}
          {app.section === 'office' && <span className="opt-in">개별 선택</span>}
        </strong>
        {!version ? (
          <span className="tile-desc">{app.section === 'custom' ? app.id : app.description}</span>
        ) : (
          <Versions v={version} target={app.targetVersion} />
        )}
        {showNote && version && <span className="tile-desc issue-note">{version.note}</span>}
      </span>
      <CheckMark on={selected} />
    </button>
  )
  if (!site) return tile
  const office = site === 'ieumOffice'
  return (
    <section
      className={office ? 'site-row office-row' : 'site-row'}
      aria-label={office ? '선택 · 문서/오피스' : app.name}
    >
      {tile}
      <button
        type="button"
        className="app-site app-icon"
        onClick={() => openTool(site)}
        title={toolLabel[site] + ' · ' + (download?.host ?? 'ieumoffice.com')}
        aria-label={office ? '공식 사이트' : toolLabel[site]}
      >
        <AppSymbol app={app} />
        <ExternalLink size={12} aria-hidden />
      </button>
    </section>
  )
}

export function UtilityCenter({ d }: { d: Desktop }) {
  const { catalog, catalogWarning, toolsReady } = d.startup!
  const [selection, setSelection] = useState<Selection>(() => new Map())
  const selected = [...selection.keys()]
  const [mode, setMode] = useState<Mode>('ensure')
  const [category, setCategory] = useState('')
  const [filter, setFilter] = useState('')
  const [term, setTerm] = useState('')
  const [batch, setBatch] = useState<Batch>()
  const [history, setHistory] = useState(false)
  const [expertOpen, setExpertOpen] = useState(false)
  const expertRef = useRef<HTMLElement>(null)
  const gridRef = useRef<HTMLDivElement>(null)
  const pageRef = useRef<HTMLDivElement>(null)
  const shown = filterApps(catalog, term, category, filter, selected, d.versions)
  const standard = shown.filter((a) => a.section === 'standard')
  const office = shown.find((a) => a.section === 'office')
  const custom = shown.filter((a) => a.section === 'custom')
  const experts = shown.filter((a) => a.section === 'expert')
  const expertSelected = catalog.filter((a) => a.section === 'expert' && selected.includes(a.id))
  const categories = [...new Set(catalog.map((item) => item.category))]
  const isUpdate = (item: App) => d.versions[item.id]?.state === 'update'
  const updates = catalog.filter(isUpdate)
  // Individual apps stay out of new bulk installs. Updates can include an
  // already installed expert app only while its section is open.
  const bulkEligible = (a: App) => a.section === 'standard' || (a.section === 'expert' && expertOpen)
  const visible = shown.filter(bulkEligible)
  const bulkApps = visible.filter((a) => !a.excludeFromSelectAll)
  const visibleUpdates = visible.filter(isUpdate)
  const expertUpdates = experts.filter(isUpdate).length
  const allUpdates = updates.filter(bulkEligible)
  const problems = catalog.filter((item) =>
    ['unknown', 'unavailable'].includes(d.versions[item.id]?.state ?? ''),
  )
  const scanning = d.busy === 'scan'
  const running = d.busy === 'queue'
  const queue = d.queue
  const checked = Object.values(d.versions).filter(Boolean).length
  const folderReady =
    toolsReady || catalog.some((a) => a.source === 'direct' && d.versions[a.id]?.installed)
  const showInstaller = problems.some((item) => d.versions[item.id]?.note.includes('앱 설치 관리자'))
  const checkAll = () => d.scanApps(catalog.map((app) => app.id))
  const isActionable = filter === 'actionable'

  function changeList(fn: () => void) {
    fn()
    if (gridRef.current) gridRef.current.scrollTop = 0
    if (pageRef.current) pageRef.current.scrollTop = 0
  }
  function toggleApp(id: string) {
    if (!selection.has(id)) setMode('ensure')
    setSelection((prev) => (prev.has(id) ? removeApps(prev, [id]) : addApps(prev, [id])))
  }
  function reset() {
    changeList(() => {
      setTerm('')
      setFilter('')
      setCategory('')
    })
  }
  function narrow(value: string) {
    changeList(() => {
      setFilter(value)
      if (value === 'portable' || (value === 'selected' && expertSelected.length)) setExpertOpen(true)
    })
  }
  function chooseUpdates() {
    setSelection(
      addApps(
        new Map(),
        visibleUpdates.map((app) => app.id),
      ),
    )
    setMode('updates')
  }
  function clear() {
    setSelection(new Map())
    setMode('ensure')
  }
  function toggleExperts() {
    setExpertOpen(!expertOpen)
    if (!expertOpen) {
      requestAnimationFrame(() => expertRef.current?.scrollIntoView?.({ block: 'nearest' }))
    }
  }
  function tiles(apps: App[]) {
    return apps.map((app) => (
      <AppTile
        key={app.id}
        app={app}
        showNote={filter === 'issues'}
        selected={selection.has(app.id)}
        version={d.versions[app.id]}
        onClick={() => toggleApp(app.id)}
        disabled={running}
        openTool={d.openTool}
      />
    ))
  }
  async function install(officeConfirmed: boolean) {
    if (!batch || d.busy) return
    const { ids, mode } = batch
    setBatch(undefined)
    d.setQueue(null)
    setHistory(true)
    await d.perform('queue', async () => {
      const q = await api.install(ids, mode, officeConfirmed)
      d.syncQueue(q)
      const retry = q.jobs
        .filter((job) => ['cancelled', 'failed', 'unconfirmed'].includes(job.phase))
        .map((job) => job.id)
      setSelection((prev) => addApps(removeApps(prev, ids), retry))
      if (q.stopping)
        d.notify(`작업 중단 · 취소 ${q.jobs.filter((j) => j.phase === 'cancelled').length}개`, true)
      else if (retry.length)
        d.notify(`작업 종료 · ${retry.length}개 항목의 사유를 작업 내역에서 확인하세요.`, true)
      else d.notify(`작업 종료 · ${q.done}개 처리`)
    })
  }

  return (
    <>
      <div className="page-content utilities" ref={pageRef}>
        <Heading
          title="유틸리티 센터"
          subtitle="필요한 앱을 선택하고 설치 전에 버전과 배포처를 확인하세요."
          actions={
            <>
              <aside className="driver-panel">
                <div className="driver-intro">
                  <GraphicsCard />
                  <h2>GPU 드라이버 안내</h2>
                  <p>이 PC에 맞는 드라이버를 확인하고 제조사 공식 페이지에서 직접 다운로드하세요.</p>
                </div>
                <DriverButton d={d} />
              </aside>
              <div className="utility-tools">
                {folderReady && (
                  <button
                    title="포터블 폴더 열기"
                    aria-label="포터블 폴더 열기"
                    className="btn square"
                    onClick={() => d.openTool('tools')}
                  >
                    <FolderOpen size={17} />
                  </button>
                )}
                <button
                  className="btn navy"
                  disabled={!!d.busy}
                  onClick={checkAll}
                  title="WinGet 원본을 갱신하고 Microsoft 포터블 도구 2개의 서명을 확인합니다. 이음오피스는 설치 여부만 확인합니다."
                >
                  <RefreshCw size={16} className={scanning ? 'spin' : ''} />
                  {scanning ? '조회 중' : '전체 버전 확인'}
                </button>
              </div>
            </>
          }
        />
        <section className="quick" aria-label="빠른 선택">
          <div className="pack-grid">
            {packs.map(([key, title, Icon]) => {
              const apps = catalog.filter((a) => a.section === 'standard' && a.packs.includes(key))
              if (!apps.length) return null
              const ids = apps.map((a) => a.id)
              const { active, count } = packStatus(selection, key, ids)
              const shared = ids.length - count
              const details = [
                apps.map((a) => a.name).join(' · '),
                active ? `중복 제외 ${count}개 선택` : `${count}개 추가`,
                shared ? `이미 포함된 앱 ${shared}개` : '',
              ]
                .filter(Boolean)
                .join(' / ')
              return (
                <button
                  key={key}
                  aria-pressed={active}
                  className="pack"
                  disabled={running}
                  onClick={() => {
                    if (!active && count) setMode('ensure')
                    setSelection((prev) => togglePack(prev, key, ids))
                    reset()
                  }}
                  title={details}
                >
                  <span className="pack-icon">
                    <Icon size={18} />
                  </span>
                  <strong>{title}</strong>
                  <small>
                    {active ? <Check size={14} aria-hidden /> : <Plus size={13} aria-hidden />}
                    {count}개
                  </small>
                </button>
              )
            })}
          </div>
        </section>
        {(scanning || checked > 0) && (
          <div className="scan-bar" role="status">
            {scanning ? (
              <>
                <Spinner />
                <span>
                  {d.stopping
                    ? '조회 취소 중'
                    : `버전 확인 중 · ${d.scan?.done ?? 0}/${d.scan?.total ?? catalog.length}개`}
                </span>
                <Progress done={d.scan?.done ?? 0} total={d.scan?.total ?? catalog.length} />
                <button className="text-action" disabled={d.stopping} onClick={d.cancel}>
                  조회 취소
                </button>
              </>
            ) : (
              <>
                <PackageCheck size={17} />
                <span>조회 {checked}개</span>
                <button
                  className="text-action"
                  onClick={() => {
                    reset()
                    setFilter('update')
                  }}
                >
                  업데이트 {updates.length}개
                </button>
                {problems.length > 0 && (
                  <button
                    className="text-action caution"
                    onClick={() => {
                      reset()
                      setFilter('issues')
                    }}
                  >
                    확인 필요 {problems.length}개
                  </button>
                )}
                {problems.some(({ id }) => id === whaleId) && (
                  <button className="text-action" onClick={() => d.openTool('whale')}>
                    웨일 공식 다운로드 <ExternalLink size={13} aria-hidden />
                  </button>
                )}
                {showInstaller && (
                  <button className="text-action" onClick={() => d.openTool('appInstaller')}>
                    앱 설치 관리자 열기
                  </button>
                )}
                {allUpdates.length > 0 && (
                  <button
                    className="text-action end"
                    title="일반 앱과 펼쳐 둔 전문가 도구의 업데이트를 확인합니다."
                    disabled={!!d.busy}
                    onClick={() => setBatch({ ids: allUpdates.map((a) => a.id), mode: 'updates' })}
                  >
                    모두 업데이트
                    <ChevronRight size={14} />
                  </button>
                )}
              </>
            )}
          </div>
        )}

        <div className="list-controls">
          <div className="app-tools">
            <h2>
              앱 목록 <span>{shown.length}</span>
            </h2>
            <label className="search">
              <Search size={16} />
              <input
                spellCheck={false}
                autoComplete="off"
                aria-label="앱 검색"
                placeholder="앱 이름 검색"
                value={term}
                onChange={(e) =>
                  changeList(() => {
                    const query = e.target.value
                    setTerm(query)
                    if (
                      query.trim() &&
                      filterApps(catalog, query, category, filter, selected, d.versions).some(
                        (a) => a.section === 'expert',
                      )
                    )
                      setExpertOpen(true)
                  })
                }
              />
              {term && (
                <button
                  className="icon-btn"
                  aria-label="검색어 지우기"
                  onClick={() => changeList(() => setTerm(''))}
                >
                  <X size={14} />
                </button>
              )}
            </label>
            <Select
              label="분류"
              value={category}
              onChange={(v) => changeList(() => setCategory(v))}
              options={[['', '전체 분류'], ...categories.map((name) => [name, name] as const)]}
            />
            <Select
              label="상태"
              value={isActionable ? '' : filter}
              onChange={narrow}
              options={filters}
            />
          </div>
          <div className="batch-tools">
            <div className="segment" role="group" aria-label="설치 상태 필터">
              <button aria-pressed={!filter} onClick={() => narrow('')}>
                전체
              </button>
              <button aria-pressed={isActionable} onClick={() => narrow('actionable')}>
                미설치 · 업데이트만
              </button>
            </div>
            <div className="bulk-select" role="group" aria-label="앱 일괄 선택">
              <button
                disabled={running || !bulkApps.length || bulkApps.every((a) => selected.includes(a.id))}
                title="현재 보이는 기본 필수와 PC 점검 앱을 추가합니다. 개별 선택 항목은 제외합니다."
                onClick={() => {
                  setMode('ensure')
                  setSelection((prev) =>
                    addApps(
                      prev,
                      bulkApps.map((a) => a.id),
                    ),
                  )
                }}
              >
                전체 선택
              </button>
              <button
                disabled={running || !visibleUpdates.length || scanning}
                title="현재 목록에서 업데이트가 확인된 앱만 선택합니다. 선택 설치 항목은 제외합니다."
                onClick={chooseUpdates}
              >
                업데이트만 선택
              </button>
              <button disabled={running || !selected.length} onClick={clear}>
                선택 해제
              </button>
            </div>
          </div>
        </div>
        <div className="app-scroll" ref={gridRef}>
          {catalogWarning && (
            <div role="alert" className="catalog-warning">
              <b>catalog.custom.json</b> · {catalogWarning}
            </div>
          )}
          {(!!standard.length || office) && (
            <div className="app-grid primary-grid">
              {tiles(standard)}
              {office && tiles([office])}
            </div>
          )}
          {custom.length > 0 && (
            <section aria-label="사용자 추가" className="custom-group">
              <div className="section-label">
                <h3>사용자 추가</h3>
                <small>catalog.custom.json · 개별 선택</small>
              </div>
              <div className="app-grid">{tiles(custom)}</div>
            </section>
          )}
          {experts.length > 0 && (
            <section className="expert-group" ref={expertRef}>
              <h3>
                <button
                  type="button"
                  className="expert-toggle"
                  aria-expanded={expertOpen}
                  aria-controls="expert-list"
                  onClick={toggleExperts}
                >
                  <Wrench size={17} aria-hidden />
                  전문가 도구 <span className="expert-count">{experts.length}개</span>
                  {expertSelected.length > 0 && <b>선택 {expertSelected.length}개</b>}
                  {expertUpdates > 0 && <b className="expert-updates">업데이트 {expertUpdates}개</b>}
                  <ChevronDown className="expert-chevron" size={18} aria-hidden />
                </button>
              </h3>
              <div id="expert-list" hidden={!expertOpen}>
                {expertOpen && <div className="app-grid">{tiles(experts)}</div>}
              </div>
            </section>
          )}
          {!shown.length && (
            <div className="no-results">
              <Search size={24} />
              {!checked &&
              (isActionable ||
                ['missing', 'current', 'installed', 'update', 'issues'].includes(filter)) ? (
                <b>
                  {scanning
                    ? '설치 상태를 확인하고 있습니다.'
                    : '전체 버전 확인을 누르면 설치 상태별로 볼 수 있습니다.'}
                </b>
              ) : (
                <b>표시할 앱이 없습니다.</b>
              )}
              <button className="text-action" onClick={reset}>
                검색 및 필터 초기화
              </button>
            </div>
          )}
          {!!shown.length && (
            <div className="catalog-note">
              <ShieldCheck size={14} />
              WinGet과 공식 배포처에서 확인합니다. 선택 설치 항목은 개별 체크하세요.
            </div>
          )}
        </div>
      </div>
      <footer className="action-bar utility-actions">
        {running ? (
          <>
            <div className="active-job">
              <Spinner />
              <span>
                설치 작업 중 {queue?.done ?? 0}/{queue?.jobs.length ?? selected.length}
              </span>
              <Progress done={queue?.done ?? 0} total={queue?.jobs.length ?? selected.length} />
            </div>
            <button className="btn" disabled={d.stopping || queue?.stopping} onClick={d.cancel}>
              {d.stopping || queue?.stopping ? '취소 요청됨' : '남은 작업 취소'}
            </button>
            <button className="btn primary" disabled={!queue} onClick={() => setHistory(true)}>
              진행 상황
            </button>
          </>
        ) : (
          <>
            <button
              className="selection"
              disabled={!selected.length}
              title="선택한 앱만 보기"
              onClick={() => {
                reset()
                narrow('selected')
              }}
            >
              <ListChecks size={18} aria-hidden />
              <span className="counter" aria-live="polite" aria-atomic="true">
                {selected.length}
              </span>
              <b>개 선택</b>
              {selected.length > 0 && <ChevronRight size={15} />}
            </button>
            {queue && (
              <button
                className="btn"
                onClick={() => setHistory(true)}
                title="최근 설치 대기열과 작업 로그"
              >
                <History size={16} />
                작업 내역
              </button>
            )}
            <button
              className="btn primary"
              disabled={!!d.busy || !selected.length}
              onClick={() => setBatch({ ids: selected, mode })}
            >
              <Download size={17} />
              {mode === 'updates' && selected.length ? '선택 업데이트' : '선택 설치·업데이트'}
            </button>
          </>
        )}
      </footer>
      {batch && (
        <BatchConfirm
          d={d}
          apps={batch.ids.map((id) => byId(catalog)[id])}
          mode={batch.mode}
          close={() => setBatch(undefined)}
          start={install}
        />
      )}
      {history && queue && (
        <QueueDrawer
          d={d}
          queue={queue}
          close={() => setHistory(false)}
          retry={(b) => {
            setHistory(false)
            setBatch(b)
          }}
        />
      )}
    </>
  )
}
