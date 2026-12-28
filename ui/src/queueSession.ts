import type { App, Batch, Job, Queue } from './model'

// Progress events omit completed batches. Keep those snapshots locally until
// the native result replaces them, including after a WebView reload.
export function mergeQueue(current: Queue | null, next: Queue, progress: boolean) {
  if (!current) return next
  const same = current.batchId === next.batchId
  if (
    next.batchId < current.batchId ||
    (same && (next.revision < current.revision || (progress && next.revision === current.revision)))
  )
    return null
  if (next.history) return next
  const { history = [], ...previous } = current
  return { ...next, history: same ? history : [...history, previous] }
}

export function isRetryableJob(job: Job) {
  return ['failed', 'denied', 'lookupError'].includes(job.phase) && !job.reboot
}

export function retryRequest(queue: Queue | null): Batch | undefined {
  if (!queue || queue.done !== queue.jobs.length) return
  const ids = queue.jobs.filter(isRetryableJob).map((job) => job.id)
  if (ids.length) return { ids, mode: queue.mode, retryBatch: queue.batchId }
}

export function stopLabel(queue: Queue | null, requested: boolean) {
  if (requested) return '취소 요청됨'
  return queue?.stopping ? '작업 중단 중' : '남은 작업 취소'
}

export function alreadyInstalled(job: Job) {
  return (
    job.phase === 'skipped' && (job.version?.state === 'current' || job.version?.state === 'installed')
  )
}

export function pendingTimeout(queue: Queue) {
  return queue.jobs.find(
    (job) => job.phase === 'timedOut' && !job.reboot && queue.blockedIds.includes(job.id),
  )
}

export function resultNotice(queue: Queue, apps: Record<string, App>) {
  const attempted = queue.jobs.filter((job) => job.attempt === queue.retries + 1)
  const first = (phase: Job['phase']) => attempted.find((job) => job.phase === phase)
  const pending = attempted.filter((job) => queue.blockedIds.includes(job.id))
  // An earlier setup can request a restart while another is still running.
  // A late reboot code for the timed-out installer itself confirms it exited.
  const timeout = pendingTimeout(queue)
  if (timeout) return `${apps[timeout.id].name} 설치 상태 확인 필요 · ${timeout.message}`
  const restart = attempted.find((job) => job.reboot && job.phase !== 'succeeded')
  if (restart)
    return restart.phase === 'failed'
      ? `${apps[restart.id].name} 재부팅 필요 · Windows를 다시 시작한 뒤 다시 시도하세요.`
      : `${apps[restart.id].name} 재부팅 필요 · Windows를 다시 시작한 뒤 설치 버전을 확인하세요.`
  const uncertain = pending.find((job) => job.phase === 'unconfirmed')
  if (uncertain)
    return `${apps[uncertain.id].name} 설치 여부 미확인 · 설치 창이 닫힌 뒤 전체 버전 확인을 눌러 주세요.`
  const denied = first('denied')
  if (denied)
    return `${apps[denied.id].name} 관리자 승인 거부 또는 권한 부족 · 권한을 확인한 뒤 작업 내역에서 재시도하세요.`
  const failed = first('failed')
  if (failed?.manualDownload)
    return `${apps[failed.id].name} 공식 파일 다운로드 또는 검증 실패 · 작업 내역의 공식 배포처를 확인하세요.`
  if (failed) return `${apps[failed.id].name} 작업 실패 · 작업 내역에서 원인을 확인하고 재시도하세요.`
  const lookup = first('lookupError')
  if (lookup)
    return `${apps[lookup.id].name} 조회 오류 · 연결 상태를 확인하고 전체 버전을 다시 조회하세요.`
  const review = first('needsCheck')
  if (review) return `${apps[review.id].name} 확인 필요 · ${review.message}`
  if (first('cancelled'))
    return `사용자 취소 · ${attempted.filter((j) => j.phase === 'cancelled').length}개 취소`
  const stopped = first('stopped')
  if (stopped) return `작업 중단 · ${stopped.message}`
}
