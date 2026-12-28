import { Fragment, useLayoutEffect, useRef, useState } from 'react'
import { Download, ExternalLink, FolderOpen, ListRestart } from 'lucide-react'
import type { Desktop } from './controller'
import {
  byId,
  needsReview,
  officialDownload,
  phaseLabel,
  sourceLabel,
  whaleId,
  type App,
  type Batch,
  type Mode,
  type Queue,
} from './model'
import { AppIcon, Modal, Progress, Select } from './shared'
import { packageName, Versions } from './UtilityVersion'
import { UtilityTerms } from './UtilityTerms'
import {
  alreadyInstalled,
  isRetryableJob,
  pendingTimeout,
  resultNotice,
  retryRequest,
  stopLabel,
} from './queueSession'

function JobMessage({
  entry,
  canRecover,
  openTool,
}: {
  entry: Queue['log'][number]
  canRecover: boolean
  openTool: Desktop['openTool']
}) {
  const site =
    canRecover &&
    ['failed', 'lookupError', 'needsCheck', 'updateCheck'].includes(entry.phase) &&
    (entry.id === whaleId || entry.manualDownload) &&
    officialDownload(entry.id)
  return (
    <span className="job-message">
      {entry.message}
      {site && (
        <span className="job-download">
          <button className="text-action" title={site.host} onClick={() => openTool(site.tool)}>
            {site.label} <ExternalLink size={13} aria-hidden />
          </button>
          {entry.phase === 'failed'
            ? '직접 설치한 뒤 ‘전체 버전 확인’을 눌러 주세요.'
            : '앱 자체 업데이트를 확인한 뒤 ‘전체 버전 확인’을 눌러 주세요.'}
        </span>
      )}
    </span>
  )
}

export function BatchConfirm({
  d,
  apps,
  mode,
  retry,
  close,
  start,
}: {
  d: Desktop
  apps: App[]
  mode: Mode
  retry: boolean
  close: () => void
  start: (officeConfirmed: boolean) => void
}) {
  const [accepted, setAccepted] = useState(false)
  const [officeAccepted, setOfficeAccepted] = useState(false)
  const office = apps.find((a) => a.source === 'ieumOffice')
  const portable = apps.some((a) => a.source === 'direct')
  const winget = apps.some((a) => a.source === 'winget')
  const bandizip = apps.some((a) => a.id === 'Bandisoft.Bandizip')
  return (
    <Modal
      wide
      title={`${apps.length}개 앱 ${mode === 'ensure' ? '설치·업데이트' : '업데이트'} 확인`}
      close={close}
      actions={
        <>
          <button className="btn" onClick={close}>
            취소
          </button>
          <button
            className="btn primary"
            disabled={!accepted || (!!office && !officeAccepted) || !!d.busy}
            onClick={() => start(officeAccepted)}
          >
            <Download size={17} />
            작업 시작
          </button>
        </>
      }
    >
      <p className="dialog-copy">
        {retry && '이전 작업에서 설치 실패, 조회 오류 또는 권한 거부가 발생한 앱만 재시도합니다. '}
        실행 직전에 설치 상태를 다시 확인합니다.{' '}
        {mode === 'updates' ? '설치된 앱만 업데이트합니다.' : '설치가 필요 없는 앱은 건너뜁니다.'}
      </p>
      <div className="review-list utility-review">
        {apps.map((app) => (
          <div className="review-row" key={app.id}>
            <AppIcon app={app} />
            <div>
              <div className="review-identity">
                <b>{app.name}</b>
                <small>
                  {sourceLabel[app.source]}
                  {app.source === 'direct' ? ' · 포터블' : ` · ${packageName(app, d.versions[app.id])}`}
                  {app.section === 'custom' && ' · 사용자 추가'}
                </small>
              </div>
              <UtilityTerms app={app} openTool={d.openTool} />
              {needsReview(d.versions[app.id]) && (
                <small className="issue-note">{d.versions[app.id]?.note}</small>
              )}
            </div>
            <Versions v={d.versions[app.id]} target={app.targetVersion} />
          </div>
        ))}
      </div>
      {office && (
        <div className="office-consent">
          <b>이음오피스 지정 버전 · Windows x64</b>
          <p>
            공식 GitHub 릴리스에서 설치 파일을 받고 크기와 SHA-256을 검사합니다. Windows 설치 창에서 직접
            진행하세요. 더 높은 버전은 유지합니다.
          </p>
          <label className="consent">
            <input
              type="checkbox"
              checked={officeAccepted}
              onChange={(e) => setOfficeAccepted(e.target.checked)}
            />
            <span>코드 서명이 없는 이음오피스 설치 파일임을 확인했습니다.</span>
          </label>
        </div>
      )}
      {winget && (
        <p className="fine">
          WinGet에서 제공하는 설치 프로그램을 순서대로 실행합니다. 기존 설치가 확인되면 해당 패키지로
          업데이트합니다. 앱에 따라 관리자 승인이나 추가 입력이 필요할 수 있습니다.
        </p>
      )}
      {bandizip && (
        <p className="fine">
          반디집은 WinGet 해시가 일치하지 않을 때만 공식 파일을 새로 받습니다. Windows에서 반디소프트
          서명과 제품·버전을 확인한 뒤 자동 설치를 계속합니다. 관리자 승인이 필요할 수 있습니다.
        </p>
      )}
      {portable && (
        <p className="fine">
          서명과 배포자를 확인한 파일은 %LocalAppData%\Dahagorae\tools에 저장합니다. 이전 버전의 도구
          폴더를 사용 중이면 그 위치를 유지합니다. 자동 실행하지 않습니다.
        </p>
      )}
      <p className="fine">
        취소하면 대기 중인 작업만 멈춥니다. 프로그램 설치는 설정 백업의 복원 대상에 포함되지 않습니다.
      </p>
      <label className="consent">
        <input type="checkbox" checked={accepted} onChange={(e) => setAccepted(e.target.checked)} />
        <span>선택한 앱{winget ? '과 WinGet 원본' : ''}의 사용 조건에 동의하고 작업을 실행합니다.</span>
      </label>
    </Modal>
  )
}

export function QueueDrawer({
  d,
  queue: current,
  blocked,
  close,
  retry,
}: {
  d: Desktop
  queue: Queue
  blocked: ReadonlySet<string>
  close: () => void
  retry: (batch: Batch) => void
}) {
  const items = byId(d.startup!.catalog)
  const [log, setLog] = useState(false)
  const [previousId, setPreviousId] = useState<number>()
  const history = current.history ?? []
  const previous = history.find((entry) => entry.batchId === previousId)
  const queue = previous ?? current
  const logList = useRef<HTMLOListElement>(null)
  const follow = useRef(true)
  useLayoutEffect(() => {
    const list = logList.current
    if (!list) follow.current = true
    else if (follow.current) list.scrollTop = list.scrollHeight
  }, [log, queue.batchId, queue.log.length])
  const running = !previous && d.busy === 'queue'
  const retryBatch = !previous && !running && retryRequest(current)
  const retryable = retryBatch ? current.jobs.filter(isRetryableJob) : []
  const retryFailed = retryable.some((job) => job.phase === 'failed')
  const retryDenied = retryable.some((job) => job.phase === 'denied')
  const retryLabels = [
    retryFailed && '실패',
    retryDenied && '권한 거부',
    retryable.some((j) => j.phase === 'lookupError') && '조회 오류',
  ].filter(Boolean)
  const notice = !previous && !running && resultNotice(current, items)
  const counts = queue.jobs.reduce<Record<string, number>>((acc, j) => {
    const key = alreadyInstalled(j) ? 'already' : j.phase
    acc[key] = (acc[key] ?? 0) + 1
    return acc
  }, {})
  const reboot = queue.jobs.some((job) => job.reboot)
  function switchBatch(id: number) {
    setPreviousId(id === current.batchId ? undefined : id)
    setLog(false)
    follow.current = true
  }
  return (
    <Modal
      drawer
      title={
        previous ? `이전 작업 #${previous.batchId}` : running ? '유틸리티 작업 중' : '최근 작업 결과'
      }
      close={close}
      actions={
        <>
          {running && (
            <button className="btn danger" disabled={d.stopping || queue.stopping} onClick={d.cancel}>
              {stopLabel(current, d.stopping)}
            </button>
          )}
          {previous && (
            <button className="btn" onClick={() => switchBatch(current.batchId)}>
              {d.busy === 'queue' ? '진행 상황 보기' : '최근 작업 보기'}
            </button>
          )}
          {retryBatch && (
            <button
              className="btn"
              disabled={!!d.busy || retryBatch.ids.some((id) => blocked.has(id))}
              onClick={() => retry(retryBatch)}
            >
              <ListRestart size={16} />
              {retryLabels.join('·')} {retryBatch.ids.length}개 재시도
            </button>
          )}
          <button className="btn primary" onClick={close}>
            {running ? '백그라운드로' : '닫기'}
          </button>
        </>
      }
    >
      {history.length > 0 && (
        <div className="queue-history">
          <Select
            label="설치 작업 선택"
            value={String(queue.batchId)}
            onChange={(id) => switchBatch(Number(id))}
            options={[...history, current].reverse().map((q) => {
              const when = q === current ? (d.busy === 'queue' ? '진행 중' : '최근 작업') : '이전 작업'
              const more = q.jobs.length > 1 ? ` 외 ${q.jobs.length - 1}개` : ''
              return [String(q.batchId), `${when} #${q.batchId} · ${items[q.jobs[0].id].name}${more}`]
            })}
          />
          <span>앱을 닫으면 상세 내역은 지워지고 설치 보류·재부팅 기록은 남습니다.</span>
        </div>
      )}
      <div className="job-summary">
        <strong>
          {queue.done} / {queue.jobs.length}개 처리
        </strong>
        <span>
          완료 {counts.succeeded ?? 0} · 실패 {counts.failed ?? 0}
          {!!counts.updateCheck && ` · 설치됨 · 업데이트 확인 필요 ${counts.updateCheck}`}
          {!!counts.needsCheck && ` · 설치 확인 필요 ${counts.needsCheck}`}
          {!!counts.lookupError && ` · 조회 오류 ${counts.lookupError}`}
          {!!counts.already && ` · 이미 설치됨 ${counts.already}`}
          {!!counts.skipped && ` · 건너뜀 ${counts.skipped}`}
          {!!counts.denied && ` · 권한 거부 ${counts.denied}`}
          {!!counts.timedOut && ` · 시간 초과 ${counts.timedOut}`}
          {!!counts.unconfirmed && ` · 확인 필요 ${counts.unconfirmed}`}
          {!!counts.cancelled && ` · 취소 ${counts.cancelled}`}
          {!!counts.stopped && ` · 중단 ${counts.stopped}`}
          {queue.retries > 0 && ` · 재시도 ${queue.retries}회`}
        </span>
      </div>
      <Progress done={queue.done} total={queue.jobs.length} />
      {notice && <p className="catalog-warning">{notice}</p>}
      {!previous && pendingTimeout(current) && (
        <p className="fine">
          앱을 닫아도 설치는 계속될 수 있습니다. 다시 실행해도 보류 기록이 유지됩니다. 설치 창이 닫힌 뒤
          설치 상태를 다시 확인하세요.
        </p>
      )}
      {(reboot || (!previous && current.rebootRequired)) && (
        <p className="fine">
          <b className="caution">{!reboot && '이전 작업 · '}재부팅 필요</b> · 설치 창이 모두 닫힌 뒤
          Windows를 다시 시작하세요. 자동으로 재부팅하지 않습니다.
        </p>
      )}
      {d.stopping && running && (
        <p className="fine">진행 중인 설치가 끝나면 대기 중인 작업을 중단합니다.</p>
      )}
      <div className="segment log-switch" role="group" aria-label="작업 내역 보기">
        <button aria-pressed={!log} onClick={() => setLog(false)}>
          앱별 상태
        </button>
        <button aria-pressed={log} onClick={() => setLog(true)}>
          작업 로그
        </button>
      </div>
      {log ? (
        <ol
          ref={logList}
          className="queue-log"
          role="log"
          aria-label="설치 작업 로그"
          tabIndex={0}
          onScroll={({ currentTarget: list }) => {
            // Respect someone reading a previous entry while new events arrive.
            follow.current = list.scrollHeight - list.scrollTop - list.clientHeight <= 4
          }}
        >
          {queue.log.length === 0 && <li>대기 중입니다.</li>}
          {queue.log.map((entry, index) => (
            <Fragment key={index}>
              {queue.retries > 0 && entry.attempt !== queue.log[index - 1]?.attempt && (
                <li className="attempt-heading">
                  {entry.attempt === 1 ? '최초 실행' : `재시도 ${entry.attempt - 1}회`}
                </li>
              )}
              <li>
                <span>{index + 1}</span>
                <b>{items[entry.id].name}</b>
                <span className={`badge ${entry.phase}`}>{phaseLabel[entry.phase]}</span>
                <JobMessage
                  entry={entry}
                  canRecover={!previous && !running && entry.attempt === current.retries + 1}
                  openTool={d.openTool}
                />
              </li>
            </Fragment>
          ))}
        </ol>
      ) : (
        <div className="review-list">
          {queue.jobs.map((job) => (
            <div className="review-row" key={job.id}>
              <AppIcon app={items[job.id]} />
              <div>
                <b>{items[job.id].name}</b>
                {job.attempt > 1 && <small className="attempt-count">재시도 {job.attempt - 1}회</small>}
                <small>
                  <JobMessage entry={job} canRecover={!previous && !running} openTool={d.openTool} />
                  {job.version?.installed && ['succeeded', 'skipped', 'updateCheck'].includes(job.phase)
                    ? ' · ' + job.version.installed
                    : ''}
                </small>
              </div>
              <span className={`badge ${job.phase}`}>
                {alreadyInstalled(job) ? '이미 설치됨' : phaseLabel[job.phase]}
              </span>
            </div>
          ))}
        </div>
      )}
      {queue.jobs.some((j) => items[j.id].source === 'direct' && j.version?.installed) && (
        <button className="text-action" onClick={() => d.openTool('tools')}>
          <FolderOpen size={15} />
          포터블 폴더 열기
        </button>
      )}
    </Modal>
  )
}
