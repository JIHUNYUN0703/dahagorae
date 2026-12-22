import { ExternalLink } from 'lucide-react'
import notices from '../../assets/utility-terms.json'
import type { Desktop } from './controller'
import type { App } from './model'

type Notice = { url: string; summary: string; caution?: boolean; label?: string }
const terms: Record<string, Notice> = notices

export function UtilityTerms({ app, openTool }: { app: App; openTool: Desktop['openTool'] }) {
  const entry = app.section !== 'custom' && Object.hasOwn(terms, app.id) && terms[app.id]
  if (!entry) return <small>사용자 추가 앱의 이용 조건은 해당 배포처에서 확인하세요.</small>
  const label = entry.label ?? '공식 약관'
  return (
    <div className="utility-terms">
      <span className={entry.caution ? 'caution' : undefined}>{entry.summary}</span>{' '}
      <button
        type="button"
        className="text-action"
        title={entry.url}
        aria-label={app.name + ' ' + label}
        onClick={() => openTool({ terms: app.id })}
      >
        {label} <ExternalLink size={12} aria-hidden />
      </button>
    </div>
  )
}
