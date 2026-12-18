import { useCallback, useEffect, useState } from 'react'
import {
  ArrowRight,
  CheckCircle2,
  ChevronDown,
  CircleAlert,
  History,
  RefreshCw,
  RotateCcw,
  ShieldCheck,
  ShieldPlus,
  X,
} from 'lucide-react'
import { api } from './bridge'
import type { Desktop } from './controller'
import {
  valueText,
  type Backup,
  type Group,
  type Outcome,
  type Preset,
  type Preview,
  type Value,
} from './model'
import { Heading, Modal, Spinner } from './shared'

function Delta({ from, to }: { from: Value; to: Value }) {
  return (
    <span className="delta">
      <span>{valueText(from)}</span>
      <ArrowRight size={14} />
      <b>{valueText(to)}</b>
    </span>
  )
}
function SettingCard({
  preset: p,
  on,
  toggle,
  disabled,
}: {
  preset: Preset
  on: boolean
  toggle: () => void
  disabled: boolean
}) {
  const [open, setOpen] = useState(false)
  return (
    <article className={`panel setting ${on ? 'chosen' : ''}`}>
      <div className="setting-top">
        <label className="check-line">
          <input type="checkbox" checked={on} onChange={toggle} disabled={!p.readable || disabled} />
          <strong>{p.title}</strong>
        </label>
        <span className={`badge ${!p.readable ? 'unknown' : p.changes ? 'info' : 'good'}`}>
          {!p.readable ? '미확인' : p.changes ? `변경 ${p.changes}개` : '이미 적용됨'}
        </span>
        <button
          className="icon-btn"
          aria-expanded={open}
          aria-label={p.title + ' 상세 경로'}
          onClick={() => setOpen(!open)}
        >
          <ChevronDown size={18} />
        </button>
      </div>
      <div className="setting-values">
        {p.values.map((v, i) => (
          <div key={v.name}>
            {open && v.path !== p.values[i - 1]?.path && <code>{v.path}</code>}
            <div className="value-row">
              <span>
                {v.name}
                {open && <small>{v.kind}</small>}
              </span>
              <Delta from={v.current} to={v.target} />
            </div>
          </div>
        ))}
      </div>
      {!p.readable && <p className="fine">읽지 못한 값이 있어 이 항목 전체를 제외합니다.</p>}
    </article>
  )
}

function ResultPanel({ outcome: r, close }: { outcome: Outcome; close: () => void }) {
  const Icon = r.success ? CheckCircle2 : CircleAlert
  return (
    <section className={`panel finish-result ${r.success ? 'ok' : 'alert'}`}>
      <div className="row">
        <Icon size={18} />
        <strong>{r.message}</strong>
        <button className="icon-btn end" aria-label="결과 닫기" onClick={close}>
          <X size={17} />
        </button>
      </div>
      {r.backup && <p>백업 · {r.backup}</p>}
      <p>복원 지점 · {r.restorePoint}</p>
      {r.recoveryNeeded && (
        <strong>자동 원복하지 못한 값이 있습니다. 실제 값과 백업을 비교하세요.</strong>
      )}
      {!!r.rows.length && (
        <div className="diff-table" role="table" aria-label="설정 변경 결과">
          <div className="diff-row header" role="row">
            <b>항목</b>
            <b>변경 전</b>
            <b>목표</b>
            <b>변경 후</b>
            <b>결과</b>
          </div>
          {r.rows.map((row) => (
            <div className="diff-row" role="row" key={row.change.Id}>
              <span title={row.path}>{row.change.Id}</span>
              <span>{valueText(row.change.Before)}</span>
              <span>{valueText(row.change.After)}</span>
              <b>{valueText(row.actual)}</b>
              <span>{row.status}</span>
            </div>
          ))}
        </div>
      )}
    </section>
  )
}

function Confirmation({
  plan,
  source,
  busy,
  close,
  apply,
}: {
  plan: Preview
  source?: Backup
  busy: boolean
  close: () => void
  apply: () => void
}) {
  return (
    <Modal
      wide
      title={plan.restore ? '백업 복원 확인' : '선택한 설정 확인'}
      close={busy ? undefined : close}
      actions={
        <>
          <button className="btn" disabled={busy} onClick={close}>
            취소
          </button>
          <button className="btn primary" disabled={busy || !plan.rows.length} onClick={apply}>
            {busy ? <Spinner /> : <ShieldCheck size={16} />}
            {busy ? '작업 중' : plan.restore ? '백업 복원 적용' : '확인 후 적용'}
          </button>
        </>
      }
    >
      {source && (
        <p className="fine">
          {source.location} · {source.name}
        </p>
      )}
      <p className="dialog-copy">
        {plan.rows.length
          ? `현재 상태를 백업한 뒤 ${plan.rows.length}개 값을 ${plan.restore ? '복원' : '변경'}합니다.`
          : '이미 같은 상태입니다. 변경할 값이 없습니다.'}
      </p>
      {plan.restore && (
        <p className="fine">
          현재 지원하는 항목만 백업 직전의 값으로 되돌립니다. 이후 직접 바꾼 값도 아래와 같이 교체됩니다.
          ‘값 없음’은 해당 값만 삭제한다는 뜻입니다.
        </p>
      )}
      <div className="review-list settings-review">
        {plan.rows.map((v) => (
          <div className="review-row" key={v.name}>
            <div>
              <b>
                {v.name} <small>{v.kind}</small>
              </b>
              <small>{v.path}</small>
            </div>
            <Delta from={v.before} to={v.after} />
          </div>
        ))}
      </div>
      <div className="fine">
        {plan.point
          ? '새 Windows 복원 지점이 확인된 경우에만 진행합니다.'
          : 'Windows 복원 지점 생성을 요청하지 않습니다.'}
        {plan.point && ' 관리자 승인이 필요합니다.'}
      </div>
      {busy && (
        <p role="status" className="callout">
          <Spinner />
          승인, 백업 및 적용 결과를 확인 중입니다. 창을 닫지 마세요.
        </p>
      )}
    </Modal>
  )
}

export function Finish({ d }: { d: Desktop }) {
  const [groups, setGroups] = useState<Preset[]>()
  const [selected, setSelected] = useState<Group[]>([])
  const [point, setPoint] = useState(true)
  const [attempted, setAttempted] = useState(false)
  const [backups, setBackups] = useState<Backup[]>()
  const [source, setSource] = useState<Backup>()
  const [preview, setPreview] = useState<Preview>()
  const [restoreId, setRestoreId] = useState('')
  const chosenBackup = backups?.find((b) => b.valid && b.id === restoreId)
  const profile = d.inspection?.report.profile
  const busy = !!d.busy
  const applying = d.busy === 'finish'
  const { perform } = d
  const refresh = useCallback(
    async (reset = false) => {
      setAttempted(true)
      const data = await perform('read', api.presets)
      if (data) {
        setGroups(data)
        setSelected((prev) =>
          data.filter((g) => g.readable && (reset ? g.selected : prev.includes(g.id))).map((g) => g.id),
        )
      } else setGroups(undefined)
    },
    [perform],
  )
  useEffect(() => {
    if (!attempted && d.tab === 'finish' && !busy) void refresh(true)
  }, [attempted, d.tab, busy, refresh])
  function toggle(id: Group) {
    setSelected((current) => (current.includes(id) ? current.filter((i) => i !== id) : [...current, id]))
  }
  const changing = (groups ?? []).filter((g) => g.readable && g.changes && selected.includes(g.id))
  const count = changing.reduce((acc, g) => acc + g.changes, 0)
  async function openBackups() {
    const files = await perform('read', api.backups)
    setBackups(files)
    setRestoreId(files?.find((x) => x.valid)?.id ?? '')
  }
  async function review(backup?: Backup) {
    setSource(backup)
    setBackups(undefined)
    const plan = await perform('read', () =>
      backup ? api.restore(backup.id, point) : api.preview(selected, point),
    )
    setPreview(plan)
  }
  function cancelPreview() {
    if (!preview || applying) return
    setPreview(undefined)
    void api.discard(preview.ticket).catch((e) => d.notify(String(e), true))
  }
  async function apply() {
    if (!preview || busy) return
    const outcome = await perform('finish', () => api.apply(preview.ticket))
    setPreview(undefined)
    if (outcome) d.setResult(outcome)
    await refresh()
    document.querySelector('.page-finish .scroll')?.scrollTo({ top: 0 })
  }
  return (
    <>
      <div className="page-content scroll">
        <Heading
          title="안전 마무리"
          subtitle="현재값과 권장값을 비교하고, 다른 값만 백업 후 변경합니다."
          actions={
            <>
              <button className="btn" disabled={busy} onClick={() => refresh(!groups)}>
                <RefreshCw size={15} />
                새로 고침
              </button>
              <button className="btn" disabled={busy} onClick={openBackups}>
                <History size={16} />
                백업 복원
              </button>
            </>
          }
        />
        {d.result && <ResultPanel outcome={d.result} close={() => d.setResult(null)} />}
        <div className="callout">
          <ShieldCheck size={20} />
          <div>
            <b>공통 4개 항목 중 읽을 수 있는 항목을 기본 선택합니다.</b>
            {profile?.ryzen && (
              <small>
                Ryzen CPU는 기본 전원 옵션인 균형 조정 유지를 권장합니다. 전원 옵션은 변경하지 않습니다.
              </small>
            )}
            <small>
              화살표는 현재값 → 권장값입니다. ‘값 없음’은 새로 만드는 값입니다. 펼침 버튼으로 경로와
              형식을 확인하세요.
            </small>
          </div>
        </div>
        {groups ? (
          <section className="setting-group">
            <h2>공통 기본</h2>
            {groups.map((group) => (
              <SettingCard
                key={group.id}
                preset={group}
                on={selected.includes(group.id)}
                toggle={() => toggle(group.id)}
                disabled={busy}
              />
            ))}
          </section>
        ) : (
          <div className="no-results">
            {busy ? (
              <>
                <Spinner />
                설정 읽기 대기 중
              </>
            ) : (
              <>
                <p>현재값을 읽지 못했습니다.</p>
                <button className="btn" onClick={() => refresh(true)}>
                  다시 읽기
                </button>
              </>
            )}
          </div>
        )}
        <p className="fine">
          저장된 레지스트리 값과 실제 효과는 Windows 버전, 정책, 드라이버에 따라 다를 수 있습니다.
          Windows Update, Defender, 서비스와 네트워크는 변경하지 않습니다.
        </p>
      </div>
      <footer className="action-bar settings-footer">
        <div className="selection-stack">
          <label className="check-line">
            <input
              type="checkbox"
              disabled={busy}
              checked={point}
              onChange={(e) => setPoint(e.target.checked)}
            />
            적용 전 Windows 복원 지점 생성
          </label>
          <small>
            {changing.length}개 항목 · {count}개 값 변경 예정
            {point && count ? ' · 관리자 승인 필요' : ''}
          </small>
        </div>
        <button className="btn primary" disabled={busy || !count} onClick={() => review()}>
          <ShieldPlus size={17} />
          선택 항목 적용
        </button>
      </footer>
      {backups && (
        <Modal
          title="이전 백업에서 되돌리기"
          close={() => setBackups(undefined)}
          actions={
            <>
              <button className="btn" onClick={() => setBackups(undefined)}>
                닫기
              </button>
              <button
                className="btn primary"
                disabled={busy || !chosenBackup}
                onClick={() => chosenBackup && review(chosenBackup)}
              >
                <RotateCcw size={15} />
                복원 미리보기
              </button>
            </>
          }
        >
          <p className="dialog-copy">
            이 PC와 계정에서 직접 만든 백업만 선택하세요. 다하고래의 설정만 복원하며 프로그램과 개인
            파일에는 영향을 주지 않습니다.
          </p>
          {backups.length ? (
            <div className="backup-list">
              {backups.map((file) => (
                <label key={file.id}>
                  <input
                    type="radio"
                    name="backup"
                    disabled={!file.valid}
                    checked={restoreId === file.id}
                    onChange={() => setRestoreId(file.id)}
                  />
                  <span>
                    <b>{file.name}</b>
                    <small>
                      {file.location}
                      {!file.valid && ' · 손상되었거나 지원하지 않는 파일'}
                    </small>
                  </span>
                </label>
              ))}
            </div>
          ) : (
            <div className="no-results">
              <History size={24} />
              사용 가능한 백업이 없습니다.
            </div>
          )}
          <p className="fine">
            실행 폴더와 %LocalAppData%\Dahagorae\backups, 이전 버전 백업 폴더에서 찾습니다.
          </p>
          <label className="check-line">
            <input type="checkbox" checked={point} onChange={(e) => setPoint(e.target.checked)} />
            복원 전 Windows 복원 지점 생성
          </label>
        </Modal>
      )}
      {preview && (
        <Confirmation
          plan={preview}
          source={source}
          busy={applying}
          close={cancelPreview}
          apply={apply}
        />
      )}
    </>
  )
}
