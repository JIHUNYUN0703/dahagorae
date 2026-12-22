import { useRef, useState } from 'react'
import { Clapperboard, ExternalLink, Gamepad2, Gpu, ScanLine, ShieldCheck } from 'lucide-react'
import { api } from './bridge'
import type { Desktop } from './controller'
import type { DriverGuide, DriverLink, DriverLookup } from './model'
import { Modal, Progress, Spinner } from './shared'

const failureMessage = {
  timeout: '5초 안에 응답을 받지 못해 수동 검색으로 전환했습니다.',
  unavailable: 'NVIDIA에 연결할 수 없어 수동 검색으로 전환했습니다.',
  invalidResult: '모델과 Windows에 맞는 결과를 확인하지 못해 수동 검색으로 전환했습니다.',
}

const channels = {
  gameReady: { name: 'Game Ready', description: '게임 플레이', icon: Gamepad2 },
  studio: { name: 'Studio', description: '영상 편집 · 디자인', icon: Clapperboard },
  security: { name: '보안 업데이트', description: 'GTX 10 시리즈 보안 드라이버', icon: ShieldCheck },
}

function linkLabel({ vendor, manual }: DriverLink, singleVendor: boolean) {
  if (!singleVendor) return vendor
  if (vendor === 'AMD') return manual ? 'AMD 자동 감지·통합 페이지' : '공식 드라이버 페이지 열기'
  return vendor + (manual ? ' 수동 검색 열기' : ' 드라이버 열기')
}

function DriverChoices({
  guide,
  disabled,
  visit,
}: {
  guide: DriverGuide
  disabled: boolean
  visit: (link: number) => void
}) {
  const releases = guide.links.some((link) => link.release)
  const first = guide.links[0]
  const singleVendor = guide.links.every((link) => link.vendor === first?.vendor)
  const radeon = singleVendor && first?.vendor === 'AMD'
  return (
    <>
      {guide.failure && (
        <p className="driver-failure" role="status">
          {failureMessage[guide.failure]}
        </p>
      )}
      {releases ? (
        <div className="driver-releases">
          {guide.links.map(({ release, url }, index) => {
            if (!release) return null
            const { name, description, icon: ChannelIcon } = channels[release.channel]
            return (
              <div key={release.channel} className="driver-release">
                <div className="driver-channel">
                  <ChannelIcon aria-hidden size={18} />
                  <strong>{name}</strong>
                  <span>{release.version}</span>
                </div>
                <small>{description}</small>
                <button
                  className="btn small primary"
                  title={url}
                  aria-label={name + ' 공식 페이지 열기'}
                  disabled={disabled}
                  onClick={() => visit(index)}
                >
                  공식 페이지 열기 <ExternalLink size={14} />
                </button>
              </div>
            )
          })}
        </div>
      ) : guide.selection ? (
        <>
          <p>공식 수동 검색에서 아래 항목을 고르세요.</p>
          <strong className="driver-selection">{guide.selection}</strong>
          <p>‘찾기’를 눌러 이 모델에 제공되는 드라이버를 확인하세요.</p>
        </>
      ) : guide.family && guide.links[0]?.vendor === 'NVIDIA' ? (
        <p>공식 수동 검색에서 시리즈, 모델, Windows를 선택한 뒤 ‘찾기’를 누르세요.</p>
      ) : radeon ? (
        <p>
          {first.manual
            ? 'AMD 통합 페이지에서 자동 감지 도구를 받거나 제품을 직접 검색하세요.'
            : 'AMD 공식 페이지에서 모델과 Windows 버전에 맞는 드라이버를 선택하세요.'}
        </p>
      ) : guide.model ? (
        <p>제조사 사이트에서 모델과 Windows 버전을 확인하세요.</p>
      ) : null}
      <div className={radeon ? 'driver-links radeon-links' : 'driver-links'}>
        {guide.links.map((link, index) =>
          link.release ? null : (
            <button
              className={radeon && index === 0 ? 'btn small primary' : 'btn small'}
              key={link.url}
              title={link.url}
              disabled={disabled}
              onClick={() => visit(index)}
            >
              {linkLabel(link, singleVendor)}
              <ExternalLink size={14} />
            </button>
          ),
        )}
      </div>
    </>
  )
}

export function DriverButton({ d }: { d: Desktop }) {
  const [open, setOpen] = useState(false)
  const [error, setError] = useState('')
  const [opening, setOpening] = useState(false)
  const [lookup, setLookup] = useState<DriverLookup>()
  const trigger = useRef<HTMLButtonElement>(null)
  const dismissed = useRef(false)

  function close() {
    dismissed.current = true
    setOpen(false)
  }

  const info =
    lookup && (!d.inspection || lookup.generation > d.inspection.generation) ? lookup : d.inspection
  const guides = info?.drivers ?? [d.startup!.driverFallback]
  const scanning = d.busy === 'detect'
  const lookingUp = d.busy === 'drivers'

  async function visit(generation: number | null, gpu: number, link: number) {
    if (opening || scanning) return
    setError('')
    setOpening(true)
    try {
      await api.driver(generation, gpu, link)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setOpening(false)
    }
  }

  async function showDrivers() {
    if (d.busy || opening || !trigger.current || trigger.current.closest('[hidden]')) return
    setError('')
    dismissed.current = false
    const result = await d.perform('drivers', api.lookupDrivers)
    // A slow request must not open a browser or a hidden dialog after a tab change.
    if (dismissed.current || !trigger.current || trigger.current.closest('[hidden]')) return
    setLookup(result)
    setOpen(true)
    const row = result?.drivers[0]
    // Only a failed lookup for a single, confirmed GeForce can open
    // the manual page automatically. All other links need a user choice.
    if (result?.drivers.length === 1 && row?.failure && row.selection) {
      const manual = row.links.findIndex(
        (link) => link.vendor === 'NVIDIA' && link.manual && !link.release,
      )
      if (manual >= 0) await visit(result.generation, 0, manual)
    }
  }

  return (
    <>
      <button
        ref={trigger}
        className="btn driver-button"
        onClick={showDrivers}
        disabled={!!d.busy || opening}
        aria-busy={lookingUp || opening}
        title={
          guides
            .map((row) => row.model)
            .filter(Boolean)
            .join(' · ') || '공식 드라이버 다운로드 안내'
        }
      >
        {lookingUp || opening ? <Spinner /> : <Gpu size={18} aria-hidden />}
        {lookingUp ? '드라이버 조회 중' : 'GPU 드라이버'}
      </button>
      {open && (
        <Modal
          title="GPU 드라이버 안내"
          close={close}
          actions={
            <button className="btn primary" onClick={close}>
              닫기
            </button>
          }
        >
          {!d.inspection && !guides.some((guide) => guide.model) && (
            <div className="driver-detect">
              {scanning ? (
                <>
                  <div role="status">
                    <Spinner />
                    {d.probe?.label ?? '내 PC'} 확인 중
                  </div>
                  <Progress done={d.probe?.done ?? 0} total={d.probe?.total ?? 15} />
                </>
              ) : (
                <>
                  <p>GPU를 다시 감지하거나 아래에서 제조사를 선택하세요.</p>
                  <button
                    className="btn"
                    disabled={!!d.busy || opening}
                    onClick={async () => {
                      setError('')
                      setLookup(undefined)
                      const detected = await d.detectHere()
                      if (dismissed.current || !trigger.current || trigger.current.closest('[hidden]'))
                        return
                      if (detected) await showDrivers()
                      else setError('GPU를 감지하지 못했습니다. 제조사를 직접 선택하세요.')
                    }}
                  >
                    <ScanLine size={16} />내 PC 감지
                  </button>
                </>
              )}
            </div>
          )}
          {!scanning &&
            guides.map((guide, gpu) => (
              <section className="driver-guide" key={gpu}>
                <header className="driver-device">
                  <span className="device-icon" aria-hidden>
                    <Gpu size={22} />
                  </span>
                  <div>
                    <h3>
                      {guides.length > 1 && <span>GPU {gpu + 1}</span>}
                      {guide.model ?? (info ? 'GPU 모델 미감지' : '제조사별 다운로드')}
                    </h3>
                    <p>
                      {guide.family && <span>{guide.family} · </span>}
                      {guide.windows ?? 'Windows 버전 미확인'}
                    </p>
                  </div>
                </header>
                <DriverChoices
                  guide={guide}
                  disabled={opening || lookingUp}
                  visit={(link) => visit(info?.generation ?? null, gpu, link)}
                />
              </section>
            ))}
          <p className="fine">
            기본 브라우저에서 공식 사이트를 엽니다. 드라이버는 직접 다운로드하며 설치 대기열에 추가되지
            않습니다.
          </p>
          {error && (
            <p role="alert" className="caution">
              {error}
            </p>
          )}
        </Modal>
      )}
    </>
  )
}
