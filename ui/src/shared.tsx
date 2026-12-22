import { useEffect, useId, useRef, type ReactNode } from 'react'
import {
  Check,
  ChevronDown,
  Cpu,
  FileText,
  FolderArchive,
  Gamepad2,
  Gauge,
  GitBranch,
  Globe,
  Gpu,
  HardDrive,
  Headphones,
  Image,
  Layers,
  LoaderCircle,
  MemoryStick,
  MessageCircle,
  Monitor,
  MonitorPlay,
  ScanSearch,
  Settings2,
  SquareActivity,
  X,
  type LucideIcon,
} from 'lucide-react'
import { whaleId, type App, type PartKind } from './model'

const appSymbols: Record<string, LucideIcon> = {
  'Bandisoft.Bandizip': FolderArchive,
  'Kakao.KakaoTalk': MessageCircle,
  'Bandisoft.BandiView': Image,
  [whaleId]: Globe,
  'Discord.Discord': Headphones,
  'Valve.Steam': Gamepad2,
  'Git.Git': GitBranch,
  'CPUID.CPU-Z': Cpu,
  'TechPowerUp.GPU-Z': Gpu,
  'CPUID.HWMonitor': SquareActivity,
  'CrystalDewWorld.CrystalDiskInfo': HardDrive,
  'CrystalDewWorld.CrystalDiskMark': Gauge,
  'OBSProject.OBSStudio': MonitorPlay,
  ieumoffice: FileText,
  autoruns: Settings2,
  procexp: ScanSearch,
}

export const partIcons: Record<PartKind, LucideIcon> = {
  cpu: Cpu,
  gpu: Gpu,
  ram: MemoryStick,
  disk: HardDrive,
  board: Monitor,
}

export function AppSymbol({ app }: { app: App }) {
  const Icon = appSymbols[app.id] ?? Layers
  return <Icon size={18} aria-hidden />
}

export function AppIcon({ app }: { app: App }) {
  return (
    <span className="app-icon" aria-hidden>
      <AppSymbol app={app} />
    </span>
  )
}

export function Spinner() {
  return <LoaderCircle className="spin" aria-hidden size={17} />
}
export function CheckMark({ on }: { on: boolean }) {
  return (
    <span aria-hidden className={`check-mark ${on ? 'on' : ''}`}>
      {on && <Check size={13} strokeWidth={3.2} />}
    </span>
  )
}

export function Heading({
  title,
  subtitle,
  actions,
}: {
  title: string
  subtitle: ReactNode
  actions?: ReactNode
}) {
  return (
    <header className="heading">
      <div>
        <h1>{title}</h1>
        <div className="subtitle">{subtitle}</div>
      </div>
      <div className="actions">{actions}</div>
    </header>
  )
}
export function Select({
  label,
  value,
  onChange,
  options,
}: {
  label: string
  value: string
  onChange: (value: string) => void
  options: readonly (readonly [string, string])[]
}) {
  return (
    <label className="select">
      <select aria-label={label} value={value} onChange={(e) => onChange(e.target.value)}>
        {options.map(([v, name]) => (
          <option key={v} value={v}>
            {name}
          </option>
        ))}
      </select>
      <ChevronDown size={15} aria-hidden />
    </label>
  )
}

export function Modal({
  title,
  children,
  actions,
  close,
  wide = false,
  drawer = false,
}: {
  title: string
  children: ReactNode
  actions: ReactNode
  close?: () => void
  wide?: boolean
  drawer?: boolean
}) {
  const id = useId()
  const ref = useRef<HTMLDialogElement>(null)
  useEffect(() => {
    const node = ref.current!
    node.showModal()
    return () => node.close()
  }, [])
  return (
    <dialog
      ref={ref}
      aria-labelledby={id}
      className={drawer ? 'modal drawer' : wide ? 'modal wide' : 'modal'}
      onCancel={(event) => {
        event.preventDefault()
        close?.()
      }}
      onClick={(event) => {
        if (event.target === event.currentTarget) close?.()
      }}
    >
      <div className="modal-inner">
        <header>
          <h2 id={id}>{title}</h2>
          {close && (
            <button aria-label="닫기" className="icon-btn" onClick={close}>
              <X size={19} />
            </button>
          )}
        </header>
        <div className="modal-body">{children}</div>
        <footer>{actions}</footer>
      </div>
    </dialog>
  )
}

export function Progress({ done, total }: { done: number; total: number }) {
  return <progress aria-label="작업 진행률" value={done} max={total || 1} />
}
