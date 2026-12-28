import { useState } from 'react'
import { RefreshCw } from 'lucide-react'
import type { Desktop } from './controller'
import { byId, type InstallRecovery } from './model'
import { Modal } from './shared'

export function InstallationRecovery({ d }: { d: Desktop }) {
  const { catalog, recovery } = d.startup!
  const [reviewed, setReviewed] = useState<InstallRecovery>()
  const [request, setRequest] = useState<{ token: string; name: string; checkRestart?: boolean }>()
  const [checked, setChecked] = useState(false)
  if (!recovery || (!recovery.items.length && !recovery.error)) return null
  const apps = byId(catalog)
  const close = () => {
    setRequest(undefined)
    setChecked(false)
  }
  const release = async () => {
    if (!checked || !request || d.busy || reviewed !== recovery) return
    close()
    setReviewed(undefined)
    await d.reviewInstallations(request.token)
  }
  return (
    <aside className="catalog-warning install-recovery" aria-label="설치 보류">
      <div>
        <b>이전 설치 작업의 완료 여부를 확인해 주세요.</b>
        <button
          className="text-action"
          disabled={!!d.busy}
          onClick={async () => {
            setReviewed(undefined)
            setReviewed(await d.reviewInstallations())
          }}
        >
          <RefreshCw size={14} aria-hidden />
          설치 상태 다시 확인
        </button>
      </div>
      {recovery.error ? (
        <div>
          <span>{recovery.error}</span>
          {reviewed === recovery && recovery.resetToken && (
            <button
              className="text-action"
              disabled={!!d.busy}
              onClick={() => setRequest({ token: recovery.resetToken!, name: '손상된 보류 기록 전체' })}
            >
              보류 기록 재설정
            </button>
          )}
        </div>
      ) : (
        <>
          <span>
            이전 설치 창이 열려 있다면 작업이 끝날 때까지 기다려 주세요. 자동으로 다시 설치하지 않습니다.
          </span>
          {recovery.items.map(({ id, installed, running, reboot, exitUnconfirmed, releaseToken }) => {
            const name = apps[id]?.name ?? id
            const status = running
              ? '설치 진행 중'
              : reboot
                ? '재부팅 필요'
                : exitUnconfirmed
                  ? '설치 종료 결과 미확인 · 재부팅이 필요할 수 있습니다'
                  : '설치 완료 여부 미확인'
            return (
              <div key={id}>
                <span>
                  <b>{name}</b> · {status}
                  {installed && ` · 확인한 버전 ${installed}`}
                  {!apps[id] && ' · 현재 목록에 없음'}
                </span>
                {reviewed === recovery && releaseToken && !running && (
                  <button
                    className="text-action"
                    disabled={!!d.busy}
                    onClick={() =>
                      setRequest({ token: releaseToken, name, checkRestart: reboot || exitUnconfirmed })
                    }
                  >
                    {name} 보류 해제
                  </button>
                )}
              </div>
            )
          })}
        </>
      )}
      {request && reviewed === recovery && (
        <Modal
          title="설치 보류 해제"
          close={close}
          actions={
            <>
              <button className="btn" onClick={close}>
                취소
              </button>
              <button className="btn danger" disabled={!checked || !!d.busy} onClick={release}>
                보류 해제 확인
              </button>
            </>
          }
        >
          <p className="dialog-copy">
            <b>{request.name}</b>의 중복 설치 방지 기록을 해제합니다. 실행 중인 설치가 있으면 해제하지
            마세요. 완료로 표시하거나 새 작업을 시작하지 않습니다.
          </p>
          <label className="consent">
            <input type="checkbox" checked={checked} onChange={(e) => setChecked(e.target.checked)} />
            <span>
              {(request.checkRestart || recovery.resetToken) && '필요한 Windows 재시작을 마쳤고, '}이전
              설치가 끝난 것을 확인하고 Windows의 설치된 앱에서 결과를 확인했습니다.
            </span>
          </label>
        </Modal>
      )}
    </aside>
  )
}
