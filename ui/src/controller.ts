import { useCallback, useEffect, useRef, useState } from 'react'
import { api, on } from './bridge'
import { mergeQueue } from './queueSession'
import {
  byId,
  needsReview,
  type Availability,
  type Batch,
  type Inspection,
  type InstallRecovery,
  type Outcome,
  type ProbeProgress,
  type Queue,
  type ScanProgress,
  type Startup,
  type Tab,
  type ToolTarget,
  type Versions,
  type Work,
} from './model'

export type Desktop = ReturnType<typeof useDesktop>
const message = (issue: unknown) => (issue instanceof Error ? issue.message : String(issue))

export function useDesktop() {
  const [startup, setStartup] = useState<Startup | null>(null)
  const [fatal, setFatal] = useState('')
  const [tab, setTab] = useState<Tab>('apps')
  const [inspection, setInspection] = useState<Inspection | null>(null)
  const generation = useRef(0)
  const [memo, setMemo] = useState('')
  const [detectFailed, setDetectFailed] = useState(false)
  const [versions, setVersions] = useState<Versions>({})
  const [queue, setQueue] = useState<Queue | null>(null)
  const currentQueue = useRef<Queue | null>(null)
  const [result, setResult] = useState<Outcome | null>(null)
  const [busy, setBusy] = useState<Work | null>(null)
  const [probe, setProbe] = useState<ProbeProgress>()
  const [scan, setScan] = useState<ScanProgress>()
  const scanningIds = useRef<Set<string> | null>(null)
  const [stopping, setStopping] = useState(false)
  const [notice, setNotice] = useState<{ text: string; error: boolean } | null>(null)
  const lock = useRef<Work | null>(null)
  const notify = useCallback((text: string, error = false) => setNotice({ text, error }), [])
  useEffect(() => {
    if (!notice) return
    const timer = window.setTimeout(() => setNotice(null), notice.error ? 8000 : 3600)
    return () => window.clearTimeout(timer)
  }, [notice])

  const syncQueue = useCallback((q: Queue, source: 'startup' | 'progress' | 'result') => {
    const next = mergeQueue(currentQueue.current, q, source === 'progress')
    if (!next) return false
    currentQueue.current = next
    setQueue(next)
    if (source !== 'startup') {
      // A scan between attempts may have newer versions for earlier successes.
      const status = q.jobs.flatMap((j) => (j.version && j.attempt === q.retries + 1 ? [j.version] : []))
      if (status.length) setVersions((prev) => ({ ...prev, ...byId(status) }))
    }
    return true
  }, [])
  useEffect(() => {
    let mounted = true
    let timer: number | undefined
    const hydrate = async () => {
      const data = await api.startup()
      if (!mounted) return
      setStartup(data)
      if (!data.queue || syncQueue(data.queue, 'startup')) setVersions(byId(data.availability))
      if (data.inspection && data.inspection.generation >= generation.current) {
        generation.current = data.inspection.generation
        setInspection(data.inspection)
      }
      setResult(data.result)
      lock.current = data.active
      setBusy(data.active)
      // Only needed if the webview was reloaded during an existing native job.
      if (data.active)
        timer = window.setTimeout(() => {
          hydrate().catch((e) => setFatal(message(e)))
        }, 650)
    }
    const listeners = [
      on('probe-progress', (p) => {
        if (lock.current === 'detect') setProbe(p)
      }),
      on('queue-progress', (q) => {
        if (lock.current === 'queue') syncQueue(q, 'progress')
      }),
      on('scan-progress', (p) => {
        if (!scanningIds.current?.has(p.item.id)) return
        setVersions((prev) => ({ ...prev, [p.item.id]: p.item }))
        setScan(p)
      }),
      on('close-blocked', () => notify('작업이 진행 중입니다. 완료된 뒤 창을 닫아 주세요.', true)),
    ]
    Promise.all(listeners)
      .then(hydrate)
      .catch((e) => {
        if (mounted) setFatal(message(e))
      })
    return () => {
      mounted = false
      window.clearTimeout(timer)
      for (const listener of listeners) void listener.then((off) => off()).catch(() => {})
    }
  }, [notify, syncQueue])

  const perform = useCallback(
    async <T>(work: Work, fn: () => Promise<T>): Promise<T | undefined> => {
      if (lock.current) {
        notify('진행 중인 작업이 끝난 뒤 다시 시도하세요.', true)
        return
      }
      setStopping(false)
      setNotice(null)
      lock.current = work
      setBusy(work)
      try {
        return await fn()
      } catch (e) {
        notify(message(e), true)
      } finally {
        lock.current = null
        setBusy(null)
        setStopping(false)
      }
    },
    [notify],
  )

  const detectOn = (destination: Tab, clearMemo = false) =>
    perform('detect', async () => {
      setProbe(undefined)
      setDetectFailed(false)
      setInspection(null)
      setTab(destination)
      try {
        const info = await api.detect()
        if (info.generation <= generation.current)
          throw new Error('이전 감지 결과입니다. 다시 감지하세요.')
        generation.current = info.generation
        if (clearMemo) setMemo('')
        setInspection(info)
        return info
      } catch (error) {
        setDetectFailed(true)
        throw error
      }
    })
  const detect = () => detectOn('inspect')
  const clearAndDetect = () => detectOn('inspect', true)
  const detectHere = () => detectOn('apps')
  const setRecovery = (recovery?: InstallRecovery) =>
    setStartup((prev) => (prev ? { ...prev, recovery } : prev))
  const reviewInstallations = (release?: string) =>
    perform('read', async () => {
      const snapshot = release ? await api.review(release) : await api.review()
      setRecovery(snapshot.recovery)
      if (snapshot.queue) syncQueue(snapshot.queue, 'startup')
      if (release) notify('보류 기록만 해제했습니다. 설치는 시작하지 않았습니다.')
      else if (!snapshot.recovery.error && !snapshot.recovery.items.length)
        notify('보류 중인 설치가 없습니다. 전체 버전 확인으로 목록을 갱신하세요.')
      return snapshot.recovery
    })
  const scanApps = (ids: string[]) =>
    perform('scan', async () => {
      setScan(undefined)
      const requested = new Set(ids)
      const unrelated = (prev: Versions) =>
        Object.fromEntries(Object.entries(prev).filter(([id]) => !requested.has(id)))
      setVersions(unrelated)
      scanningIds.current = requested
      let found: Availability[] = []
      try {
        found = await api.scan(ids)
      } finally {
        // Stop progress before waiting for the installer snapshot. Cancelled
        // or failed scans can return only a subset, even after emitting more.
        scanningIds.current = null
        const verified = byId(found)
        setVersions((prev) => ({ ...unrelated(prev), ...verified }))
      }
      if (
        currentQueue.current?.blockedIds.length ||
        startup?.recovery?.items.length ||
        startup?.recovery?.error
      ) {
        // Only native code can confirm a timed-out installer has exited.
        const snapshot = await api.startup()
        setRecovery(snapshot.recovery)
        if (snapshot.queue) syncQueue(snapshot.queue, 'startup')
      }
      const count = found.filter((s) => s.state === 'update').length
      const failed = found.filter(needsReview).length
      notify(
        `버전 확인 ${found.length}/${ids.length}개 · 업데이트 ${count}개${failed ? ` · 확인 필요 ${failed}개` : ''}`,
        failed > 0,
      )
    })
  const runQueue = ({ ids, mode, retryBatch }: Batch, officeConfirmed: boolean) =>
    perform('queue', async () => {
      // Hide the previous batch while waiting for the first native event, but
      // restore it if starting a new batch fails before any progress arrives.
      setQueue(null)
      try {
        const { recovery, ...q } = await api.install(ids, mode, officeConfirmed, retryBatch)
        if (recovery) setRecovery(recovery)
        if (syncQueue(q, 'result')) return q
      } catch (error) {
        // A second process may have installed a guard since the dialog opened.
        const snapshot = await api.startup().catch(() => null)
        if (snapshot?.recovery) setRecovery(snapshot.recovery)
        throw error
      } finally {
        setQueue(currentQueue.current)
      }
    })
  const cancel = async () => {
    setStopping(true)
    try {
      await api.cancel()
    } catch (e) {
      setStopping(false)
      notify(message(e), true)
    }
  }
  const openTool = (t: ToolTarget) => api.tool(t).catch((e) => notify(message(e), true))
  return {
    startup,
    fatal,
    inspection,
    versions,
    tab,
    setTab,
    queue,
    runQueue,
    result,
    setResult,
    busy,
    perform,
    probe,
    scan,
    stopping,
    notice,
    setNotice,
    notify,
    detect,
    clearAndDetect,
    detectFailed,
    memo,
    setMemo,
    detectHere,
    scanApps,
    reviewInstallations,
    cancel,
    openTool,
  }
}
