import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import type {
  Availability,
  Backup,
  Card,
  DriverLookup,
  Group,
  Inspection,
  InstallRecovery,
  Mode,
  Outcome,
  Preset,
  Preview,
  ProbeProgress,
  Queue,
  ScanProgress,
  Startup,
  ToolTarget,
} from './model'

export const api = {
  startup: () => invoke<Startup>('bootstrap'),
  detect: () => invoke<Inspection>('detect_pc'),
  lookupDrivers: () => invoke<DriverLookup>('lookup_drivers'),
  presets: () => invoke<Preset[]>('settings_view'),
  preview: (selected: Group[], point: boolean) => invoke<Preview>('preview_finish', { selected, point }),
  backups: () => invoke<Backup[]>('list_backups'),
  restore: (id: string, point: boolean) => invoke<Preview>('preview_restore', { id, point }),
  discard: (ticket: number) => invoke<void>('discard_preview', { ticket }),
  apply: (ticket: number) => invoke<Outcome>('commit_finish', { ticket, confirmed: true }),
  scan: (ids: string[]) => invoke<Availability[]>('scan_apps', { ids }),
  review: (release?: string) =>
    invoke<{ recovery: InstallRecovery; queue: Queue | null }>('review_installations', {
      release,
      confirmed: !!release,
    }),
  install: (ids: string[], mode: Mode, officeConfirmed = false, retryBatch?: number) =>
    invoke<Queue & { recovery?: InstallRecovery }>('run_queue', {
      ids,
      mode,
      confirmed: true,
      officeConfirmed,
      retryBatch,
    }),
  driver: (generation: number | null, gpu: number, link: number) =>
    invoke<void>('open_driver', { generation, gpu, link }),
  cancel: () => invoke<void>('cancel_work'),
  tool: (target: ToolTarget) => invoke<void>('open_tool', { target }),
  card: (generation: number, memo: string) => invoke<Card>('shipping_card', { generation, memo }),
  copy: (
    generation: number,
    memo: string,
    payload: { format: 'text' } | { format: 'png'; image: string },
  ) => invoke<void>('copy_card', { generation, memo, payload }),
}

interface Events {
  'probe-progress': ProbeProgress
  'scan-progress': ScanProgress
  'queue-progress': Queue
  'close-blocked': null
}
export function on<K extends keyof Events>(event: K, callback: (v: Events[K]) => void) {
  return listen<Events[K]>(event, (e) => callback(e.payload))
}
