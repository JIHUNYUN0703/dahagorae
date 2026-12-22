import type { App, Batch, Mode } from './model'

// Only an explicit preset membership opts a built-in app into bulk actions.
// Filtering and folding the list never change this policy.
export function inPreset(app: App) {
  return (
    app.section === 'standard' &&
    !app.excludeFromSelectAll &&
    app.packs.some((name) => name === '기본' || name === '점검')
  )
}

// Each ID occurs once, in installation order. A direct selection and multiple
// presets can keep the same app selected. Its first source owns the visible count.
type Source = Mode | `pack:${string}`
export type Selection = ReadonlyMap<string, readonly Source[]>

const packSource = (key: string): Source => `pack:${key}`
const isPack = (source: Source) => source.startsWith('pack:')

export function addApps(selection: Selection, ids: string[], mode: Mode = 'ensure'): Selection {
  const next = new Map(selection)
  for (const id of ids) {
    if (!next.has(id)) next.set(id, [mode])
  }
  return next
}

export function removeApps(selection: Selection, ids: string[]): Selection {
  const next = new Map(selection)
  const broken = new Set<string>()
  for (const id of ids) {
    for (const source of next.get(id) ?? []) {
      if (isPack(source)) broken.add(source)
    }
    next.delete(id)
  }
  // A manual exclusion breaks every affected preset. Keep its other checks
  // as individual choices unless another intact preset still selects them.
  if (broken.size) {
    for (const [id, sources] of next) {
      const kept = sources.filter((source) => !isPack(source) || !broken.has(source))
      next.set(id, kept.length ? kept : ['ensure'])
    }
  }
  return next
}

export function packStatus(selection: Selection, key: string, ids: string[]) {
  const tag = packSource(key)
  const active = ids.length > 0 && ids.every((id) => selection.get(id)?.includes(tag))
  const count = ids.filter((id) => (active ? selection.get(id)?.[0] === tag : !selection.has(id))).length
  return { active, count }
}

export function togglePack(selection: Selection, key: string, ids: string[]): Selection {
  const { active, count } = packStatus(selection, key, ids)
  if (!active && count === 0) return selection
  const next = new Map(selection)
  const tag = packSource(key)
  for (const id of ids) {
    const sources = selection.get(id) ?? []
    const kept = active ? sources.filter((source) => source !== tag) : [...sources, tag]
    if (kept.length) next.set(id, kept)
    else next.delete(id)
  }
  return next
}

// Each native queue has one mode. A preset may add checks, but it cannot
// grant permission to install an app selected only for updates.
export function selectionBatches(selection: Selection, retry?: Batch): Batch[] {
  const groups: Record<Mode, Set<string>> = { updates: new Set(), ensure: new Set() }
  for (const [id, sources] of selection) {
    const mode = sources.includes('updates') ? 'updates' : 'ensure'
    groups[mode].add(id)
  }
  const batches: Batch[] = []
  for (const mode of ['updates', 'ensure'] as const) {
    const ids = groups[mode]
    if (!ids.size) continue
    // The backend also checks the original order and batch ID on retry.
    const isRetry =
      retry?.mode === mode && retry.ids.length === ids.size && retry.ids.every((id) => ids.has(id))
    batches.push(isRetry ? retry : { ids: [...ids], mode })
  }
  return batches
}
