import { ChevronDown } from 'lucide-react'
import { useEffect, useRef, useState, type CSSProperties } from 'react'

const MENU_WIDTH = 224
/** The most the menu takes: two entries, each a title and two lines of help */
const MENU_HEIGHT = 150

/** One Import button for a narrow list header: it opens a small menu, files or a folder. */
export function ImportMenu({ busy, filesHelp, folderHelp, onPick }: { busy: boolean; filesHelp: string; folderHelp: string; onPick: (what: 'files' | 'folder') => void }) {
  const [open, setOpen] = useState(false)
  // Placed against the window, so the list's scrolling doesn't clip it; kept on screen, above the button if need be
  const [at, setAt] = useState<CSSProperties>({})
  const box = useRef<HTMLSpanElement>(null)
  const toggle = () => {
    const r = box.current?.getBoundingClientRect()
    if (r) {
      const left = Math.max(8, Math.min(r.right - MENU_WIDTH, window.innerWidth - MENU_WIDTH - 8))
      // Above the button when the window ends too soon under it
      const below = window.innerHeight - r.bottom - 6 >= MENU_HEIGHT || r.top < window.innerHeight - r.bottom
      setAt({ position: 'fixed', left, width: MENU_WIDTH, ...(below ? { top: r.bottom + 6 } : { bottom: window.innerHeight - r.top + 6 }) })
    }
    setOpen((o) => !o)
  }
  useEffect(() => {
    if (!open) return
    const away = (e: MouseEvent) => !box.current?.contains(e.target as Node) && setOpen(false)
    const key = (e: KeyboardEvent) => e.key === 'Escape' && setOpen(false)
    const close = () => setOpen(false)
    window.addEventListener('mousedown', away)
    window.addEventListener('keydown', key)
    window.addEventListener('resize', close)
    window.addEventListener('scroll', close, true)
    return () => {
      window.removeEventListener('mousedown', away)
      window.removeEventListener('keydown', key)
      window.removeEventListener('resize', close)
      window.removeEventListener('scroll', close, true)
    }
  }, [open])
  const pick = (what: 'files' | 'folder') => {
    setOpen(false)
    onPick(what)
  }
  return (
    <span ref={box} className="relative flex-none">
      <button type="button" className="ct-btn ct-btn-sm gap-1" aria-haspopup="menu" aria-expanded={open} disabled={busy} onClick={toggle}>
        Import
        <ChevronDown aria-hidden className="size-3.5" />
      </button>
      {open && (
        <div role="menu" style={at} className="ct-card z-50 flex flex-col p-1 shadow-lg">
          <button type="button" role="menuitem" className="flex flex-col items-start gap-0.5 rounded-lg px-2.5 py-2 text-left hover:bg-[var(--hover)]" onClick={() => pick('files')}>
            <span className="text-[13px] font-medium">Files…</span>
            <span className="text-xs text-[var(--mfg)]">{filesHelp}</span>
          </button>
          <button type="button" role="menuitem" className="flex flex-col items-start gap-0.5 rounded-lg px-2.5 py-2 text-left hover:bg-[var(--hover)]" onClick={() => pick('folder')}>
            <span className="text-[13px] font-medium">Folder…</span>
            <span className="text-xs text-[var(--mfg)]">{folderHelp}</span>
          </button>
        </div>
      )}
    </span>
  )
}
