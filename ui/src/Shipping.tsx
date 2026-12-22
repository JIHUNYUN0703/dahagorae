import { useEffect, useState } from 'react'
import { CheckCircle2, ClipboardCopy, FileImage, LockKeyhole, NotebookPen } from 'lucide-react'
import { api } from './bridge'
import type { Desktop } from './controller'
import type { Card } from './model'
import { detectedAt } from './model'
import { drawCard } from './cardImage'
import { NeedDetection } from './Inspection'
import { Heading, Spinner } from './shared'

type Ready = { memo: string; data: Card; image?: string; imageError?: string }
export function Shipping({ d }: { d: Desktop }) {
  // This component is keyed by generation. Only the draft lives across scans.
  const { memo, setMemo } = d
  const [ready, setReady] = useState<Ready>()
  const [error, setError] = useState('')
  const info = d.inspection
  useEffect(() => {
    if (!info || d.tab !== 'card') return
    let current = true
    setError('')
    const timer = window.setTimeout(
      async () => {
        try {
          const data = await api.card(info.generation, memo)
          if (!current) return
          try {
            const image = await drawCard(data)
            if (current) setReady({ memo, data, image })
          } catch (e) {
            if (current) setReady({ memo, data, imageError: e instanceof Error ? e.message : String(e) })
          }
        } catch (e) {
          if (current) {
            setError(String(e))
            setReady(undefined)
          }
        }
      },
      memo.length > 0 ? 120 : 0,
    )
    return () => {
      current = false
      window.clearTimeout(timer)
    }
  }, [memo, info, d.tab])
  // Keep the layout stable while typing. Only the current, fully validated card
  // can ever be copied. A failed validation clears the preview entirely.
  const card = ready?.memo === memo ? ready : undefined
  const updating = !!info && !card && !error
  async function copy(image: boolean) {
    if (!info || !card || (image && !card.image)) return
    await d.perform('copy', async () => {
      await api.copy(
        info.generation,
        memo,
        image ? { format: 'png', image: card.image!.split(',')[1] } : { format: 'text' },
      )
      d.notify(image ? '출고 카드 이미지가 복사됐습니다.' : '출고 카드 텍스트가 복사됐습니다.')
    })
  }
  return (
    <div className="page-content scroll">
      <Heading
        title="출고 카드"
        subtitle={
          info
            ? `${detectedAt(info.time)} 감지 기준 · 자동 판정과 사용자 메모를 구분해 표시합니다.`
            : '출고할 PC의 사양과 검수 결과를 공유하세요.'
        }
      />
      {!info && !memo ? (
        <NeedDetection d={d} card />
      ) : (
        <div className="shipping-layout">
          <section className="shipping-preview" aria-busy={updating}>
            {!info ? (
              <NeedDetection d={d} card />
            ) : ready?.image && !error ? (
              <>
                <img
                  className="shipping-image"
                  src={ready.image}
                  alt="PC 출고 카드 미리보기"
                  aria-hidden={updating}
                  draggable={false}
                  onContextMenu={(e) => e.preventDefault()}
                />
                {updating && (
                  <span className="preview-busy" role="status">
                    <Spinner />
                    메모 반영 중
                  </span>
                )}
                {card && (
                  <div className="sr-only">
                    {card.data.lines.map((l) => (
                      <p key={l.title}>
                        {l.title} {l.value} {l.detail}
                      </p>
                    ))}
                    <p>
                      감지 일시 {card.data.detectedAt} · 다하고래 v{card.data.version}
                    </p>
                    <p>
                      기본 설정 검수{' '}
                      {card.data.assessment.summary.map((c) => `${c.label} ${c.count}`).join(' · ')}
                    </p>
                    <p>{card.data.assessment.attention.join(' ')}</p>
                    <p>부품 정보 확인 {card.data.assessment.componentSummary}</p>
                    {card.data.assessment.components.map((f) => (
                      <p key={f.target + f.code}>{f.message}</p>
                    ))}
                    <p>종합 결과 {card.data.assessment.verdict}</p>
                    {card.data.memo && <p>사용자 작성 · {card.data.memo}</p>}
                    <p>{card.data.assessment.scope.join(' · ')}</p>
                  </div>
                )}
              </>
            ) : (
              <div className="panel no-results">
                {error
                  ? '메모를 수정하면 미리보기가 표시됩니다.'
                  : (card?.imageError ?? (
                      <>
                        <Spinner />
                        카드 준비 중
                      </>
                    ))}
              </div>
            )}
          </section>
          <section className="panel memo">
            <h2>
              <NotebookPen size={18} />
              벤치마크 / 세팅 메모
            </h2>
            <textarea
              spellCheck={false}
              autoComplete="off"
              aria-label="벤치마크 / 세팅 메모"
              value={memo}
              onChange={(e) => setMemo(e.target.value)}
              maxLength={160}
              disabled={d.busy === 'copy' || d.busy === 'detect'}
              placeholder="예) 저소음 설정 적용 · 모니터 144 Hz로 변경"
              rows={5}
              aria-invalid={!!error}
            />
            <div className="memo-count">
              <span>{memo ? '' : '선택 사항'}</span>
              {memo.length} / 160
            </div>
            {error && (
              <p role="alert" className="error-text">
                {error}
              </p>
            )}
            <p className="fine">
              직접 작성한 내용은 자동 판정에 포함되지 않습니다. 이름, 연락처, PC 이름, 일련번호는 적지
              마세요.
            </p>
            <div className="copy-actions">
              <button
                className="btn primary"
                disabled={!!d.busy || !card?.image || !!error}
                onClick={() => copy(true)}
              >
                <FileImage size={17} />
                이미지 복사 (PNG)
              </button>
              <button
                className="btn"
                disabled={!!d.busy || !card || !!error}
                onClick={() => copy(false)}
              >
                <ClipboardCopy size={16} />
                텍스트 복사
              </button>
            </div>
            <div className="copy-privacy">
              <small>
                <LockKeyhole size={14} />
                클립보드 기록·동기화 제외 요청
              </small>
              <small>
                <CheckCircle2 size={14} />
                파일 저장 및 외부 전송 없음
              </small>
            </div>
          </section>
        </div>
      )}
    </div>
  )
}
