import { useEffect, useId } from 'react'
import { create } from 'zustand'

/**
 * Edits that aren't saved, and what waits on your answer. An editor says it has some (`useUnsaved`); whatever would
 * lose them (another screen, another agent type, a tab, its own Discard) goes through `guard`, which asks first. The
 * app draws the question once, in App.
 */
export const useUnsavedStore = create<{
  /** What would be lost, by editor: "This agent type has changes that aren't saved." */
  flags: Record<string, string>
  /** What you were doing when asked, in order: done if you choose to drop the edits */
  pending: (() => void)[]
  guard: (action: () => void) => void
  drop: () => void
  stay: () => void
}>((set, get) => ({
  flags: {},
  pending: [],
  guard: (action) => {
    // One handler may do two things (open an agent type, then show its screen): both wait on the same answer
    if (!passing && (get().pending.length || Object.keys(get().flags).length)) set({ pending: [...get().pending, action] })
    else action()
  },
  drop: () => {
    const actions = get().pending
    set({ pending: [] })
    // An editor that is still there afterwards, with its edits, still counts: its flag goes only with it
    passing = true
    try {
      actions.forEach((action) => action())
    } finally {
      passing = false
    }
  },
  stay: () => set({ pending: [] }),
}))

/** True while what you agreed to is being done: nothing in it asks again */
let passing = false

/** The sentence to show: what the first editor with unsaved edits would lose */
export const unsavedWhat = (flags: Record<string, string>): string | null => Object.values(flags).at(0) ?? null

/** Does it now, or after asking when an editor has edits that aren't saved */
export const guard = (action: () => void) => useUnsavedStore.getState().guard(action)

export function flag(id: string, what: string | null) {
  const { [id]: _, ...rest } = useUnsavedStore.getState().flags
  useUnsavedStore.setState({ flags: what === null ? rest : { ...rest, [id]: what } })
}

/** Says this editor has unsaved edits while `dirty`; they stop counting when it is saved, reset or goes away. */
export function useUnsaved(dirty: boolean, what: string) {
  const id = useId()
  useEffect(() => {
    if (!dirty) return
    flag(id, what)
    return () => flag(id, null)
  }, [id, dirty, what])
}
