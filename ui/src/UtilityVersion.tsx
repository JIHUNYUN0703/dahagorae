import { ArrowRight } from 'lucide-react'
import { statusLabel, type App, type Availability } from './model'

export function packageName(app: App, version?: Availability) {
  if (app.installer) return app.installer
  return version?.package ?? [app.id, app.alternate].filter(Boolean).join(' / ')
}
export function Versions({ v, target }: { v?: Availability; target?: string }) {
  if (!v) return null
  const current = v.installed
  const candidate = target ? '지정 ' + target : v.latest
  return (
    <span className="versions" title={v.note}>
      <span className={`state ${v.state}`}>{statusLabel[v.state]}</span>
      {v.state === 'unlinked' ? (
        <span>{current ?? '버전 미확인'}</span>
      ) : v.state === 'update' && current && candidate ? (
        <span>
          {current} <ArrowRight size={12} /> {candidate}
        </span>
      ) : (
        <span>{current ?? (target ? candidate : v.latest ? '최신 ' + v.latest : '')}</span>
      )}
    </span>
  )
}
