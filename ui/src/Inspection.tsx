import { useState } from 'react'
import {
  ArrowRight,
  CheckCircle2,
  CircleAlert,
  CircleHelp,
  Cpu,
  ExternalLink,
  Info,
  MonitorCheck,
  RefreshCw,
  ScanLine,
  ShieldCheck,
  TriangleAlert,
} from 'lucide-react'
import mark from '../../assets/icon.svg'
import type { Desktop } from './controller'
import { DriverButton } from './DriverButton'
import {
  detectedAt,
  levelLabel,
  toolLabel,
  type Assessment,
  type Check,
  type Finding,
  type Part,
} from './model'
import { Heading, Modal, Progress, Spinner, partIcons } from './shared'

const icons = {
  good: CheckCircle2,
  review: CircleAlert,
  warning: TriangleAlert,
  info: Info,
  unknown: CircleHelp,
}

function Workstation() {
  return (
    <svg className="workstation" viewBox="0 0 272 165" fill="none" aria-hidden>
      <ellipse cx="139" cy="149" rx="114" ry="7.5" fill="currentColor" opacity=".07" />
      <path
        d="M98 109v24l-22 8v4h78v-4l-22-8v-24"
        fill="var(--line)"
        stroke="var(--illustration)"
        strokeWidth="2.7"
        strokeLinejoin="round"
      />
      <rect
        x="18"
        y="16"
        width="194"
        height="103"
        rx="10"
        stroke="var(--illustration)"
        fill="var(--surface)"
        strokeWidth="3.2"
      />
      <rect x="26" y="24" width="178" height="87" rx="5" fill="var(--accent-soft)" />
      <path
        d="M41 68h39l8-14 12 30 14-53 15 62 12-34 7 9h38"
        stroke="var(--accent)"
        strokeWidth="3"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <rect
        x="190"
        y="50"
        width="56"
        height="97"
        rx="7"
        fill="var(--surface)"
        stroke="var(--illustration)"
        strokeWidth="3"
      />
      <circle
        cx="218"
        cy="71"
        r="6.5"
        fill="var(--accent-soft)"
        stroke="var(--accent)"
        strokeWidth="2.5"
      />
      <path
        d="M206 92h22m-22 8h22m-22 8h22"
        stroke="var(--illustration)"
        strokeLinecap="round"
        strokeWidth="3"
      />
      <g transform="rotate(-7 58 122)">
        <image href={mark} x="34" y="98" width="49" height="49" />
      </g>
      <path
        d="M231 11v20m-10-10h20M253 32v10m-5-5h10"
        stroke="var(--accent)"
        strokeLinecap="round"
        strokeWidth="2.5"
      />
    </svg>
  )
}

export function NeedDetection({ d, card = false }: { d: Desktop; card?: boolean }) {
  const pending = d.busy === 'detect'
  return (
    <div className="empty-card panel">
      <Workstation />
      <h2>
        {pending
          ? '내 PC를 확인하고 있습니다'
          : d.detectFailed
            ? '감지 결과를 가져오지 못했습니다'
            : card
              ? '출고 카드에 담을 사양이 필요합니다'
              : '내 PC의 출고 준비 상태를 확인하세요'}
      </h2>
      {pending ? (
        <div className="detect-progress">
          <Progress done={d.probe?.done ?? 0} total={d.probe?.total ?? 15} />
          <p>
            {d.probe
              ? `${d.probe.label} 확인 · ${d.probe.done} / ${d.probe.total}`
              : 'Windows 조회 준비 중'}
          </p>
        </div>
      ) : (
        <p>
          {d.detectFailed
            ? `${d.memo ? '출고 메모는 유지했습니다. ' : ''}이전 결과는 공유할 수 없습니다. 다시 감지하세요.`
            : card
              ? '먼저 사양과 자동 검수 결과를 가져오세요.'
              : 'CPU, 그래픽 카드, 메모리, 저장장치와 메인보드 사양을 읽고 7가지 항목을 검수합니다.'}
        </p>
      )}
      <button className="btn primary large" onClick={d.detect} disabled={!!d.busy}>
        {pending ? <Spinner /> : <ScanLine size={19} />}내 PC 감지
      </button>
      <small>
        <ShieldCheck size={15} />
        읽기 전용 · 사양 정보 외부 전송 없음
      </small>
    </div>
  )
}

function CheckRow({ item, d, details }: { item: Check; d: Desktop; details: boolean }) {
  const Icon = icons[item.level]
  const link = item.link
  return (
    <div className="check-row">
      <div className="check-label">
        <span className={`badge ${item.level}`}>
          <Icon size={13} />
          {levelLabel[item.level]}
        </span>
        <strong>{item.title}</strong>
      </div>
      <div className="check-detail">
        {item.detail}
        {details && <small>{item.source}</small>}
      </div>
      {link && (
        <button className="btn small" onClick={() => d.openTool(link)}>
          {toolLabel[link]}
          <ExternalLink size={13} />
        </button>
      )}
    </div>
  )
}

function FindingRow({ item }: { item: Finding }) {
  const Icon = icons[item.level]
  return (
    <div className="finding-row">
      <span className={`badge ${item.level}`}>
        <Icon size={13} />
        {levelLabel[item.level]}
      </span>
      <div>
        <strong>{item.message}</strong>
        <small>{item.advice}</small>
      </div>
    </div>
  )
}

function Verdict({ result, showFindings }: { result: Assessment; showFindings: boolean }) {
  const Icon = icons[result.level]
  return (
    <section className="panel verdict" aria-label="종합 결과">
      <div className="verdict-header">
        <h2>종합 결과</h2>
        <strong className={`badge ${result.level}`}>
          <Icon size={16} /> {result.verdict}
        </strong>
        <span>부품 정보 확인 · {result.componentSummary}</span>
      </div>
      {showFindings &&
        result.components.map((item) => <FindingRow key={item.target + item.code} item={item} />)}
      <small className="scope-note">{result.scope.join(' · ')}</small>
    </section>
  )
}

function PartCard({ part, details, findings }: { part: Part; details: boolean; findings: Finding[] }) {
  const Icon = partIcons[part.kind]
  return (
    <article className="panel part">
      <h3>
        <span className="part-icon">
          <Icon size={18} />
        </span>
        {part.title}
        {part.integrated !== null && (
          <span className="badge info">{part.integrated ? '내장' : '외장'}</span>
        )}
      </h3>
      {part.facts.map((fact) => (
        <div className="part-row" key={fact.label}>
          <span>{fact.label}</span>
          <div>
            <b
              className={fact.value ? '' : 'muted'}
              title={fact.bytes ? `${BigInt(fact.bytes).toLocaleString('ko-KR')} 바이트` : undefined}
            >
              {fact.value ?? '미확인'}
            </b>
            {details && (
              <small>
                {fact.source}
                {fact.bytes && (
                  <>
                    {' '}
                    · <span className="bytes">{BigInt(fact.bytes).toLocaleString('ko-KR')} B</span>
                  </>
                )}
              </small>
            )}
          </div>
        </div>
      ))}
      {details && part.kindSource && (
        <small>
          {part.kindSource} = {String(part.integrated)}
        </small>
      )}
      {findings.map((item) => (
        <FindingRow key={item.code} item={item} />
      ))}
    </article>
  )
}

export function InspectionTab({ d }: { d: Desktop }) {
  const [view, setView] = useState<'qc' | 'parts'>('qc')
  const [confirm, setConfirm] = useState(false)
  function rescan(clear: boolean) {
    setConfirm(false)
    setView('qc')
    if (clear) void d.clearAndDetect()
    else void d.detect()
  }
  const [details, setDetails] = useState(true)
  const info = d.inspection
  const checks = info?.report.checks ?? []
  return (
    <div className="page-content scroll">
      <Heading
        title="사양 · 자동 검수"
        subtitle={
          info
            ? `${detectedAt(info.time)} 감지 · 이 PC에서만 확인합니다.`
            : '사양 감지는 Windows 설정을 변경하지 않습니다.'
        }
        actions={
          info && (
            <>
              <DriverButton d={d} />
              <button
                className="btn"
                disabled={!!d.busy}
                onClick={() => {
                  if (d.memo.trim()) setConfirm(true)
                  else rescan(false)
                }}
                title="현재 PC 사양과 기본 설정을 다시 확인합니다."
              >
                <RefreshCw size={16} />
                다시 감지
              </button>
              <button className="btn primary" onClick={() => d.setTab('card')}>
                출고 카드 보기
                <ArrowRight size={15} />
              </button>
            </>
          )
        }
      />
      {confirm && (
        <Modal
          title="다시 감지할 때 출고 메모를 유지할까요?"
          close={() => setConfirm(false)}
          actions={
            <>
              <button className="btn" onClick={() => setConfirm(false)}>
                취소
              </button>
              <button className="btn" disabled={!!d.busy} onClick={() => rescan(true)}>
                메모 비우고 다시 감지
              </button>
              <button className="btn primary" disabled={!!d.busy} onClick={() => rescan(false)}>
                메모 유지하고 다시 감지
              </button>
            </>
          }
        >
          새 감지 결과로 출고 카드를 만듭니다. 감지에 실패하면 메모를 그대로 보관합니다.
        </Modal>
      )}
      {!info ? (
        <NeedDetection d={d} />
      ) : (
        <>
          <div className="view-bar">
            <div className="segment">
              <button aria-pressed={view === 'qc'} onClick={() => setView('qc')}>
                <MonitorCheck size={16} />
                자동 검수
              </button>
              <button aria-pressed={view === 'parts'} onClick={() => setView('parts')}>
                <Cpu size={16} />
                부품별 사양
              </button>
            </div>
            <label className="check-line">
              <input type="checkbox" checked={details} onChange={(e) => setDetails(e.target.checked)} />
              출처 표시
            </label>
          </div>
          <Verdict result={info.report.assessment} showFindings={view === 'qc'} />
          {view === 'qc' ? (
            <>
              <div className="panel qc">
                <div className="summary">
                  <h2>
                    기본 설정 검수 <span>{checks.length}</span>
                  </h2>
                  {info.report.assessment.summary.map(({ level, label, count }) => (
                    <span key={level} className={`badge ${level}`}>
                      {label} {count}
                    </span>
                  ))}
                </div>
                {checks.map((item) => (
                  <CheckRow key={item.title} d={d} item={item} details={details} />
                ))}
                <div className="qc-note">
                  <Info size={15} />
                  메모리 모듈 정보만으로 실제 채널 모드와 XMP/EXPO 적용 여부를 확정할 수 없습니다.
                </div>
              </div>
            </>
          ) : (
            <>
              <div className="part-grid">
                {info.report.parts.map((p) => (
                  <PartCard
                    key={p.title}
                    part={p}
                    details={details}
                    findings={info.report.assessment.components.filter((f) => f.target === p.title)}
                  />
                ))}
              </div>
              <p className="fine">
                전용 VRAM에는 공유 메모리를 포함하지 않습니다. RAM 속도는 펌웨어가 보고한 설정값입니다.
                저장장치 용량은 물리 디스크 기준이며, 1 GB는 10억 바이트, 1 GiB는
                1,073,741,824바이트입니다.
              </p>
            </>
          )}
          {details && info.report.issues.length > 0 && (
            <details className="panel probe-details">
              <summary>조회 출처 참고 사항 ({info.report.issues.length})</summary>
              <p>
                다른 출처에서 확인한 정보는 누락으로 집계하지 않습니다. 이 기록은 카드에서 제외됩니다.
              </p>
              <small>{info.report.issues.join(' / ')}</small>
            </details>
          )}
        </>
      )}
    </div>
  )
}
