import { useLayoutEffect, useRef, useState } from 'react'
import { Download, ExternalLink, FolderOpen, ListRestart } from 'lucide-react'
import type { Desktop } from './controller'
import {
  byId,
  officialDownload,
  phaseLabel,
  sourceLabel,
  whaleId,
  type App,
  type Mode,
  type Queue,
} from './model'
import { AppIcon, Modal, Progress } from './shared'
import { packageName, Versions } from './UtilityVersion'

export type Batch = { ids: string[]; mode: Mode }

function JobMessage({
  entry,
  openTool,
}: {
  entry: Queue['log'][number]
  openTool: Desktop['openTool']
}) {
  const site =
    ['failed', 'unconfirmed'].includes(entry.phase) &&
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
          직접 설치한 뒤 ‘전체 버전 확인’을 눌러 주세요.
        </span>
      )}
    </span>
  )
}

export function BatchConfirm({
  d,
  apps,
  mode,
  close,
  start,
}: {
  d: Desktop
  apps: App[]
  mode: Mode
  close: () => void
  start: (officeConfirmed: boolean) => void
}) {
  const [accepted, setAccepted] = useState(false)
  const [officeAccepted, setOfficeAccepted] = useState(false)
  const office = apps.find((a) => a.source === 'ieumOffice')
  const portable = apps.some((a) => a.source === 'direct')
  const winget = apps.some((a) => a.source === 'winget')
  const bandisoft = apps.some((a) => a.id === 'Bandisoft.BandiView' || a.id === 'Bandisoft.Bandizip')
  return (
    <Modal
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
        실행 직전에 설치 상태를 다시 확인합니다.{' '}
        {mode === 'updates' ? '설치된 앱만 업데이트합니다.' : '설치가 필요 없는 앱은 건너뜁니다.'}
      </p>
      <div className="review-list">
        {apps.map((app) => (
          <div className="review-row" key={app.id}>
            <AppIcon app={app} />
            <div>
              <b>{app.name}</b>
              <small>
                {sourceLabel[app.source]}
                {app.source === 'direct' ? ' · 포터블' : ` · ${packageName(app, d.versions[app.id])}`}
                {app.section === 'custom' && ' · 사용자 추가'}
              </small>
              {['unknown', 'unavailable'].includes(d.versions[app.id]?.state ?? '') && (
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
      {bandisoft && (
        <p className="fine">
          반디뷰·반디집은 WinGet 해시가 일치하지 않을 때만 공식 파일을 새로 받습니다. Windows에서
          반디소프트 서명과 제품·버전을 확인한 뒤 자동 설치를 계속합니다. 관리자 승인이 필요할 수
          있습니다.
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
  queue,
  close,
  retry,
}: {
  d: Desktop
  queue: Queue
  close: () => void
  retry: (batch: Batch) => void
}) {
  const items = byId(d.startup!.catalog)
  const [log, setLog] = useState(false)
  const logList = useRef<HTMLOListElement>(null)
  const follow = useRef(true)
  useLayoutEffect(() => {
    const list = logList.current
    if (!list) follow.current = true
    else if (follow.current) list.scrollTop = list.scrollHeight
  }, [log, queue.log.length])
  const failed = queue.jobs.filter((j) => j.phase === 'failed').map((j) => j.id)
  const running = d.busy === 'queue'
  const counts = queue.jobs.reduce<Record<string, number>>((acc, j) => {
    acc[j.phase] = (acc[j.phase] ?? 0) + 1
    return acc
  }, {})
  return (
    <Modal
      drawer
      title={running ? '유틸리티 작업 중' : '최근 작업 결과'}
      close={close}
      actions={
        <>
          {running && (
            <button className="btn danger" disabled={d.stopping || queue.stopping} onClick={d.cancel}>
              {d.stopping || queue.stopping ? '취소 요청됨' : '남은 작업 취소'}
            </button>
          )}
          {!running && failed.length > 0 && (
            <button
              className="btn"
              disabled={!!d.busy}
              onClick={() => retry({ ids: failed, mode: queue.mode })}
            >
              <ListRestart size={16} />
              실패 {failed.length}개 재시도
            </button>
          )}
          <button className="btn primary" onClick={close}>
            {running ? '백그라운드로' : '닫기'}
          </button>
        </>
      }
    >
      <div className="job-summary">
        <strong>
          {queue.done} / {queue.jobs.length}개 처리
        </strong>
        <span>
          완료 {counts.succeeded ?? 0} · 건너뜀 {counts.skipped ?? 0} · 실패 {failed.length}
          {!!counts.unconfirmed && ` · 확인 필요 ${counts.unconfirmed}`}
          {!!counts.cancelled && ` · 취소 ${counts.cancelled}`}
        </span>
      </div>
      <Progress done={queue.done} total={queue.jobs.length} />
      {!running && queue.jobs.some((j) => j.reboot) && (
        <p className="fine">설치를 마치려면 Windows를 다시 시작하세요. 자동으로 재부팅하지 않습니다.</p>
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
            <li key={index}>
              <span>{index + 1}</span>
              <b>{items[entry.id].name}</b>
              <span className={`badge ${entry.phase}`}>{phaseLabel[entry.phase]}</span>
              <JobMessage entry={entry} openTool={d.openTool} />
            </li>
          ))}
        </ol>
      ) : (
        <div className="review-list">
          {queue.jobs.map((job) => (
            <div className="review-row" key={job.id}>
              <AppIcon app={items[job.id]} />
              <div>
                <b>{items[job.id].name}</b>
                <small>
                  <JobMessage entry={job} openTool={d.openTool} />
                  {job.version?.installed && ['succeeded', 'skipped'].includes(job.phase)
                    ? ' · ' + job.version.installed
                    : ''}
                </small>
              </div>
              <span className={`badge ${job.phase}`}>{phaseLabel[job.phase]}</span>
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
