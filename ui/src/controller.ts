import { useCallback, useEffect, useRef, useState } from 'react'
import { api, on } from './bridge'
import {
  byId,
  type Inspection,
  type Outcome,
  type ProbeProgress,
  type Queue,
  type ScanProgress,
  type Startup,
  type Tab,
  type Tool,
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
  const [versions, setVersions] = useState<Versions>({})
  const [queue, setQueue] = useState<Queue | null>(null)
  const [result, setResult] = useState<Outcome | null>(null)
  const [busy, setBusy] = useState<Work | null>(null)
  const [probe, setProbe] = useState<ProbeProgress>()
  const [scan, setScan] = useState<ScanProgress>()
  const [stopping, setStopping] = useState(false)
  const [notice, setNotice] = useState<{ text: string; error: boolean } | null>(null)
  const lock = useRef<Work | null>(null)
  const notify = useCallback((text: string, error = false) => setNotice({ text, error }), [])
  useEffect(() => {
    if (!notice) return
    const timer = window.setTimeout(() => setNotice(null), notice.error ? 8000 : 3600)
    return () => window.clearTimeout(timer)
  }, [notice])

  const syncQueue = useCallback((q: Queue) => {
    setQueue(q)
    const status = q.jobs.flatMap((j) => (j.version ? [j.version] : []))
    setVersions((prev) => ({ ...prev, ...byId(status) }))
  }, [])
  useEffect(() => {
    let mounted = true
    let timer: number | undefined
    const hydrate = async () => {
      const data = await api.startup()
      if (!mounted) return
      setStartup(data)
      setVersions(byId(data.availability))
      setInspection(data.inspection)
      setQueue(data.queue)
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
      on('probe-progress', (p) => setProbe(p)),
      on('queue-progress', syncQueue),
      on('scan-progress', (p) => {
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

  const detectOn = (destination: Tab) =>
    perform('detect', async () => {
      setProbe(undefined)
      setInspection(null)
      setTab(destination)
      const info = await api.detect()
      setInspection(info)
      return info
    })
  const detect = () => detectOn('inspect')
  const detectHere = () => detectOn('apps')
  const scanApps = (ids: string[]) =>
    perform('scan', async () => {
      setScan(undefined)
      setVersions((prev) => Object.fromEntries(Object.entries(prev).filter(([id]) => !ids.includes(id))))
      const found = await api.scan(ids)
      setVersions((prev) => ({ ...prev, ...byId(found) }))
      const count = found.filter((s) => s.state === 'update').length
      const failed = found.filter((s) => s.state === 'unavailable' || s.state === 'unknown').length
      notify(
        `버전 확인 ${found.length}/${ids.length}개 · 업데이트 ${count}개${failed ? ` · 확인 필요 ${failed}개` : ''}`,
        failed > 0,
      )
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
  const openTool = (t: Tool) => api.tool(t).catch((e) => notify(message(e), true))
  return {
    startup,
    fatal,
    inspection,
    versions,
    tab,
    setTab,
    queue,
    setQueue,
    syncQueue,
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
    detectHere,
    scanApps,
    cancel,
    openTool,
  }
}
