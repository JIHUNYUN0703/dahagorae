// Each ID occurs once, in installation order. A direct selection and multiple
// presets can keep the same app selected. Its first source owns the visible count.
type Source = string | null
export type Selection = ReadonlyMap<string, readonly Source[]>

export function addApps(selection: Selection, ids: string[]): Selection {
  const next = new Map(selection)
  for (const id of ids) {
    if (!next.has(id)) next.set(id, [null])
  }
  return next
}

export function removeApps(selection: Selection, ids: string[]): Selection {
  const next = new Map(selection)
  const broken = new Set<string>()
  for (const id of ids) {
    for (const source of next.get(id) ?? []) {
      if (source !== null) broken.add(source)
    }
    next.delete(id)
  }
  // A manual exclusion breaks every affected preset. Keep its other checks
  // as individual choices unless another intact preset still selects them.
  if (broken.size) {
    for (const [id, sources] of next) {
      const kept = sources.filter((source) => source === null || !broken.has(source))
      next.set(id, kept.length ? kept : [null])
    }
  }
  return next
}

export function packStatus(selection: Selection, key: string, ids: string[]) {
  const active = ids.every((id) => selection.get(id)?.includes(key))
  const count = ids.filter((id) => (active ? selection.get(id)?.[0] === key : !selection.has(id))).length
  return { active, count }
}

export function togglePack(selection: Selection, key: string, ids: string[]): Selection {
  const next = new Map(selection)
  const { active } = packStatus(selection, key, ids)
  for (const id of ids) {
    const sources = selection.get(id) ?? []
    const kept = active ? sources.filter((source) => source !== key) : [...sources, key]
    if (kept.length) next.set(id, kept)
    else next.delete(id)
  }
  return next
}
