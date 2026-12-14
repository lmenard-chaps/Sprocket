import { create } from 'zustand'
import { guard } from '@/lib/unsaved'

/**
 * Which agent type the Agents screen shows: `shared/<id>`, or `local/<workflow>/<id>` for one still defined in a
 * workflow file; and whether it is open (else the cards of all of them). The Overview sets it when a proposal is
 * opened there.
 */
export const useAgentSelection = create<{ selected: string | null; open: boolean; select: (key: string | null) => void; close: () => void }>((set, get) => ({
  selected: null,
  open: false,
  // Another agent type, or back to the cards: an editor with edits that aren't saved asks first
  select: (selected) => (selected === get().selected && get().open ? undefined : guard(() => set({ selected, open: selected !== null }))),
  close: () => guard(() => set({ open: false })),
}))
