import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { X } from 'lucide-react'
import { useState } from 'react'
import { api, type AppError, type LibraryEntry, type LibraryText } from '@/lib/api'
import { guard, useUnsaved } from '@/lib/unsaved'

/**
 * A skill's SKILL.md or a command's file, edited in place: Save writes the file Sprocket points to, the one Claude
 * Code reads too. A file changed elsewhere since it was opened is left alone, with why.
 */
export function LibraryEditor({ kind, entry, onClose }: { kind: 'skill' | 'command'; entry: LibraryEntry; onClose: () => void }) {
  const queryClient = useQueryClient()
  const key = ['library-text', kind, entry.id]
  const read = useQuery<LibraryText, AppError>({ queryKey: key, queryFn: () => api.libraryText(kind, entry.id), staleTime: Infinity, gcTime: 0, retry: false })
  // What is typed, until it is saved or dropped: none shows the file's text
  const [draft, setDraft] = useState<string | null>(null)
  const text = draft ?? read.data?.text ?? ''
  const dirty = draft !== null && draft !== read.data?.text
  useUnsaved(dirty, `This ${kind} has changes that aren't saved.`)
  const save = useMutation<LibraryText, AppError>({
    mutationFn: () => api.saveLibraryText(kind, entry.id, text, read.data?.text ?? ''),
    onSuccess: (saved) => {
      queryClient.setQueryData(key, saved)
      setDraft(null)
      // Its description comes from the text
      void queryClient.invalidateQueries({ queryKey: [kind === 'skill' ? 'skills' : 'commands'] })
    },
  })
  const reload = () => {
    save.reset()
    setDraft(null)
    void read.refetch()
  }
  const error = (save.error ?? read.error)?.message

  return (
    <section aria-label={`The ${kind} ${entry.id}`} className="enter flex min-h-0 min-w-0 flex-1 flex-col gap-3 rounded-[18px] bg-[var(--raise)] p-4">
      <div className="flex items-start gap-3">
        <div className="flex min-w-0 flex-1 flex-col gap-0.5">
          <h2 className="truncate text-lg font-semibold ct-mono">{entry.id}</h2>
          <span className="truncate text-xs text-[var(--mfg)]" title={read.data?.path ?? entry.source}>
            {read.data?.path ?? entry.source}
          </span>
        </div>
        <button
          type="button"
          className="flex size-10 flex-none items-center justify-center rounded-xl text-[var(--mfg)] transition-colors hover:bg-[var(--hover)] hover:text-[var(--fg)]"
          aria-label={`Close the ${kind}`}
          title="Close"
          onClick={onClose}
        >
          <X className="size-[18px]" />
        </button>
      </div>
      <textarea
        aria-label={kind === 'skill' ? 'SKILL.md' : 'The command file'}
        className="ct-input min-h-[320px] flex-1 resize-none p-3 text-[13px] leading-relaxed ct-mono"
        spellCheck={false}
        disabled={!read.data || save.isPending}
        value={text}
        onChange={(e) => setDraft(e.target.value)}
      />
      {error && (
        <p role="alert" className="rounded-xl bg-[var(--t-f-bg)] p-2 text-xs text-[var(--t-f)]">
          {error}
        </p>
      )}
      <div className="flex flex-wrap items-center gap-2">
        <button type="button" className="ct-btn ct-btn-sm ct-btn-primary" disabled={!dirty || save.isPending} onClick={() => save.mutate()}>
          Save
        </button>
        <button type="button" className="ct-btn ct-btn-sm" disabled={save.isPending} title="Reads the file again and drops what you typed" onClick={() => guard(reload)}>
          {dirty ? 'Drop changes' : 'Reload'}
        </button>
        <span className="min-w-0 flex-1 text-xs text-[var(--mfg)]">
          {dirty ? 'Not saved.' : 'Save writes this file, which Claude Code reads too. Steps get it as it is when they start.'}
        </span>
      </div>
      {(read.data?.others.length ?? 0) > 0 && (
        <div className="flex flex-col gap-1.5">
          <span className="text-xs font-semibold text-[var(--mfg)]">Other files of the skill, edited in its folder</span>
          <span className="flex flex-wrap gap-1">
            {read.data?.others.map((f) => (
              <span key={f} className="rounded-lg bg-[var(--panel)] px-2 py-0.5 text-xs ct-mono">
                {f}
              </span>
            ))}
          </span>
        </div>
      )}
    </section>
  )
}
