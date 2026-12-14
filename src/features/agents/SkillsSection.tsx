import { useMutation, useQueryClient } from '@tanstack/react-query'
import { open as openDialog } from '@tauri-apps/plugin-dialog'
import { X } from 'lucide-react'
import { useState } from 'react'
import { ImportMenu } from '@/components/ImportMenu'
import { api, type AppError, type ImportedEntries } from '@/lib/api'
import { guard } from '@/lib/unsaved'
import { useCommands, useSkills } from '@/lib/queries'
import { LibraryEditor } from './LibraryEditor'

/** What each kind is, in its own words */
const KINDS = {
  skill: {
    title: 'Skills',
    noun: 'skill',
    queryKey: 'skills',
    useList: useSkills,
    importer: api.importSkills,
    remove: api.removeSkill,
    what: 'given to agent steps',
    empty: 'No skill yet. Import Claude Code skills to give them to agent steps.',
    keeps: 'its folder stays',
  },
  command: {
    title: 'Commands',
    noun: 'command',
    queryKey: 'commands',
    useList: useCommands,
    importer: api.importCommands,
    remove: api.removeCommand,
    what: 'given to agent steps',
    empty: 'No command yet. Import Claude Code commands to give them to agent steps.',
    keeps: 'its file stays',
  },
} as const

/**
 * The skills or commands steps can be given: Claude Code skill folders or command files Sprocket points to, read as
 * they are now. One opens beside the list, to edit its text.
 */
export function SkillsSection({ kind }: { kind: keyof typeof KINDS }) {
  const k = KINDS[kind]
  const queryClient = useQueryClient()
  const list = k.useList()
  const reload = () => void queryClient.invalidateQueries({ queryKey: [k.queryKey] })
  const importer = useMutation<ImportedEntries | null, AppError, 'files' | 'folder'>({
    mutationFn: async (what) => {
      const picked =
        kind === 'skill'
          ? await openDialog({ directory: true, multiple: true, title: what === 'folder' ? 'Import a folder of skills, such as .claude/skills' : "Import skills: each skill's folder" })
          : what === 'folder'
            ? await openDialog({ directory: true, multiple: true, title: 'Import a folder of commands, such as .claude/commands' })
            : await openDialog({ multiple: true, title: 'Import commands', filters: [{ name: 'Commands', extensions: ['md'] }] })
      const paths = picked === null ? [] : Array.isArray(picked) ? picked : [picked]
      return paths.length ? k.importer(paths) : null
    },
    onSuccess: reload,
  })
  const remove = useMutation<void, AppError, string>({ mutationFn: (id) => k.remove(id), onSuccess: reload })
  const items = list.data?.items ?? []
  const [openId, setOpenId] = useState<string | null>(null)
  const opened = items.find((s) => s.id === openId)
  const error = (importer.error ?? remove.error ?? (list.error as AppError | null))?.message

  return (
    <section role="tabpanel" aria-label={k.title} className={opened ? 'flex min-h-0 flex-1 gap-3' : 'flex flex-col'}>
      <div className={opened ? 'flex w-[clamp(240px,30%,340px)] flex-none flex-col gap-1 overflow-y-auto' : 'flex min-w-0 flex-1 flex-col gap-1'}>
      <div className="flex items-center gap-2.5 px-2 pt-1.5 pb-2.5">
        <h1 className="text-base font-semibold">{k.title}</h1>
        <span className="min-w-0 flex-1 truncate text-xs text-[var(--mfg)]">
          {list.data ? `${items.length} ${k.noun}${items.length === 1 ? '' : 's'} · ${k.what}` : ''}
        </span>
        <ImportMenu
          busy={importer.isPending}
          filesHelp={kind === 'skill' ? "One skill's folder (it has a SKILL.md), or several" : "Command files (.md), named after their file"}
          folderHelp={kind === 'skill' ? 'Every skill in a folder, such as .claude/skills' : 'Every command in a folder, such as .claude/commands'}
          onPick={(what) => importer.mutate(what)}
        />
      </div>
      {error && <p className="px-2 pb-1 text-xs text-[var(--t-f)]">{error}</p>}
      {importer.data && (
        <div className="mx-1 mb-1 flex flex-col gap-1 rounded-xl bg-[var(--raise)] p-2.5 text-xs">
          <span className="flex items-center gap-2">
            <span className="flex-1">
              Imported {importer.data.added.length} {k.noun}
              {importer.data.added.length === 1 ? '' : 's'}
              {importer.data.added.length > 0 && `: ${importer.data.added.join(', ')}`}
            </span>
            <button type="button" className="text-[var(--mfg)] hover:text-[var(--fg)]" aria-label="Dismiss" onClick={() => importer.reset()}>
              <X className="size-3.5" />
            </button>
          </span>
          {importer.data.problems.map((p) => (
            <span key={`${p.file}:${p.message}`} className="text-[var(--t-f)]">
              {p.file.split(/[\\/]/).at(-1)}: {p.message}
            </span>
          ))}
        </div>
      )}
      {items.map((s) => (
        <div key={s.id} className="flex items-center gap-1">
          <button
            type="button"
            className="ct-row min-h-[52px] min-w-0 flex-1"
            aria-current={s.id === opened?.id ? 'true' : undefined}
            title={`Edit the ${k.noun} ${s.id}`}
            onClick={() => s.id !== openId && guard(() => setOpenId(s.id))}
          >
            <span className="flex min-w-0 flex-1 flex-col gap-px text-left">
              <span className="truncate font-semibold ct-mono">{s.id}</span>
              <span className="truncate text-xs text-[var(--mfg)]" title={`${s.description ?? ''}\n${s.source}`}>
                {s.description ?? s.source}
              </span>
            </span>
          </button>
          <button
            type="button"
            className="flex size-8 flex-none items-center justify-center rounded-lg text-[var(--mfg)] hover:bg-[var(--hover)] hover:text-[var(--fg)]"
            aria-label={`Remove the ${k.noun} ${s.id}`}
            title={`Remove from Sprocket: ${k.keeps}, and steps that list it can't start until it is back`}
            disabled={remove.isPending}
            onClick={() => remove.mutate(s.id)}
          >
            <X className="size-4" />
          </button>
        </div>
      ))}
      {list.data?.problems.map((p) => (
        <p key={`${p.file}:${p.message}`} className="mx-2 rounded-xl bg-[var(--t-f-bg)] p-2 text-xs text-[var(--t-f)]">
          {p.file.split(/[\\/]/).at(-1)}: {p.message}
        </p>
      ))}
      {list.data && !items.length && !list.data.problems.length && <p className="px-2 text-[13px] text-[var(--mfg)]">{k.empty}</p>}
      </div>
      {opened && <LibraryEditor key={opened.id} kind={kind} entry={opened} onClose={() => guard(() => setOpenId(null))} />}
    </section>
  )
}
