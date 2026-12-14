import { useMutation, useQueryClient } from '@tanstack/react-query'
import { Check } from 'lucide-react'
import { useState } from 'react'
import { useRunSelection } from '@/features/runs/useRunSelection'
import { api, type AppError, type Approval, type Run } from '@/lib/api'
import { when, workLabel, workTitle } from '@/lib/format'
import { useNav } from '@/lib/nav'

/** What a tool ask wants to do, shortest useful form first. */
export function describeInput(input: unknown): string {
  if (input && typeof input === 'object') {
    const o = input as Record<string, unknown>
    for (const key of ['command', 'file_path', 'url', 'pattern', 'query']) {
      if (typeof o[key] === 'string') return o[key] as string
    }
  }
  return JSON.stringify(input, null, 2)
}

/** An agent's question to a person (Claude Code's AskUserQuestion): the questions of the call, as far as they can be read */
interface AskedQuestion {
  question: string
  header?: string
  multiSelect?: boolean
  options: { label: string; description?: string }[]
}

export function askedQuestions(approval: Pick<Approval, 'kind' | 'toolName' | 'input'>): AskedQuestion[] | null {
  if (approval.kind !== 'tool' || approval.toolName !== 'AskUserQuestion') return null
  const list = (approval.input as { questions?: unknown } | null)?.questions
  if (!Array.isArray(list)) return []
  return list.flatMap((q): AskedQuestion[] => {
    if (!q || typeof q !== 'object' || typeof (q as AskedQuestion).question !== 'string') return []
    const options = Array.isArray((q as AskedQuestion).options) ? (q as AskedQuestion).options.filter((o) => o && typeof o.label === 'string') : []
    return [{ ...(q as AskedQuestion), options }]
  })
}

/** The questions of an agent, each with its options to press and a line for another answer. All answered: Send. */
function QuestionForm({ questions, busy, onSend }: { questions: AskedQuestion[]; busy: boolean; onSend: (answers: Record<string, string>) => void }) {
  const [picked, setPicked] = useState<Record<string, string[]>>({})
  const [other, setOther] = useState<Record<string, string>>({})
  const answer = (q: AskedQuestion) => [...(picked[q.question] ?? []), other[q.question]?.trim() ?? ''].filter(Boolean).join(', ')
  const ready = questions.length > 0 && questions.every((q) => answer(q))
  const toggle = (q: AskedQuestion, label: string) =>
    setPicked((p) => {
      const now = p[q.question] ?? []
      const next = now.includes(label) ? now.filter((l) => l !== label) : q.multiSelect ? [...now, label] : [label]
      return { ...p, [q.question]: next }
    })
  return (
    <div className="flex flex-col gap-3">
      {questions.map((q) => (
        <fieldset key={q.question} className="flex flex-col gap-1.5">
          <legend className="mb-1.5 text-[13px] font-medium">
            {q.question}
            {q.multiSelect && <span className="text-[var(--mfg)]"> (several can apply)</span>}
          </legend>
          <div className="flex flex-wrap gap-1.5">
            {q.options.map((o) => {
              const on = (picked[q.question] ?? []).includes(o.label)
              return (
                <button
                  key={o.label}
                  type="button"
                  className="inline-flex min-h-9 items-center gap-1.5 rounded-[18px] border px-3.5 text-[13px] font-medium"
                  style={
                    on
                      ? { background: 'var(--ct-accent-soft)', color: 'var(--ct-accent-text)', borderColor: 'var(--ct-accent-ring)' }
                      : { background: 'var(--ct-surface)', color: 'var(--ct-text-2, var(--fg))', borderColor: 'var(--ct-control)' }
                  }
                  aria-pressed={on}
                  title={o.description}
                  onClick={() => toggle(q, o.label)}
                >
                  {on && <Check aria-hidden className="size-3.5" strokeWidth={2.4} />}
                  {o.label}
                </button>
              )
            })}
          </div>
          {q.options.some((o) => o.description) && (
            <ul className="text-xs text-[var(--mfg)]">
              {q.options.filter((o) => o.description).map((o) => (
                <li key={o.label}>
                  <span className="font-medium">{o.label}</span>: {o.description}
                </li>
              ))}
            </ul>
          )}
          <input
            className="ct-input"
            aria-label={`Another answer to: ${q.question}`}
            placeholder={q.options.length ? 'Or another answer' : 'Your answer'}
            value={other[q.question] ?? ''}
            onChange={(e) => setOther((o) => ({ ...o, [q.question]: e.target.value }))}
          />
        </fieldset>
      ))}
      <button
        type="button"
        className="ct-btn ct-btn-sm ct-btn-approve self-start"
        disabled={busy || !ready}
        onClick={() => onSend(Object.fromEntries(questions.map((q) => [q.question, answer(q)])))}
      >
        Send {questions.length > 1 ? 'answers' : 'answer'}
      </button>
    </div>
  )
}

/**
 * A gate (approval step) or a tool ask, in the mockup's orange card: what it is, the run, Approve and
 * Reject. What the agent produced or wants to do opens on demand; Reject first asks for a reason.
 * `showRun` adds the link to the run, for lists outside it.
 */
export function ApprovalCard({ approval, run, showRun = false }: { approval: Approval; run: Run; showRun?: boolean }) {
  const queryClient = useQueryClient()
  const go = useNav((s) => s.go)
  const select = useRunSelection((s) => s.select)
  const [rejecting, setRejecting] = useState(false)
  const [details, setDetails] = useState(false)
  const [reason, setReason] = useState('')
  const decide = useMutation({
    mutationFn: (approve: boolean) => api.decide(approval.id, approve, reason),
    onSettled: () => queryClient.invalidateQueries({ queryKey: ['runs'] }),
  })
  // A question's answers travel as the approval's reason, question to answer: the agent host puts them in the call
  const answerIt = useMutation({
    mutationFn: (answers: Record<string, string>) => api.decide(approval.id, true, JSON.stringify(answers)),
    onSettled: () => queryClient.invalidateQueries({ queryKey: ['runs'] }),
  })
  const tool = approval.kind === 'tool'
  const job = run.jobs.find((j) => j.id === approval.jobId)
  const questions = askedQuestions(approval)
  const title = questions
    ? `The ${job?.stepId.replace(/~you$/, '')} agent asks you ${questions.length > 1 ? 'questions' : 'a question'}`
    : tool
      ? `The ${job?.stepId.replace(/~you$/, '')} agent wants to use ${approval.toolName}`
      : `Approve the step "${job?.stepId}"`

  return (
    <div className="flex flex-col gap-2.5 rounded-[16px] bg-[var(--t-w-bg)] p-4">
      <div className="flex flex-wrap items-center gap-3">
        <span className="flex min-w-0 flex-[1_1_260px] flex-col gap-1">
          <span className="flex items-center gap-2.5 text-[15px] font-semibold">
            <span aria-hidden className="pulse size-2.5 flex-none rounded-full bg-[var(--t-w)]" style={{ ['--pc' as string]: 'color-mix(in srgb, var(--t-w) 55%, transparent)' }} />
            {title}
          </span>
          <span className="text-[13px] text-[var(--mfg)]">
            <span className="ct-mono">{workLabel(run)}</span> {workTitle(run) ?? ''} · {run.workflowName} #{run.number} · {when(approval.createdAt)}
          </span>
        </span>
        {!questions && (
          <button type="button" className="ct-btn ct-btn-sm ct-btn-approve" disabled={decide.isPending} onClick={() => decide.mutate(true)}>
            Approve
          </button>
        )}
        <button
          type="button"
          className="ct-btn ct-btn-sm"
          disabled={decide.isPending || answerIt.isPending}
          title={questions ? 'The agent decides by itself, and says what it assumed' : undefined}
          onClick={() => (rejecting ? decide.mutate(false) : setRejecting(true))}
        >
          {questions ? (rejecting ? "Don't answer" : "Don't answer…") : rejecting ? 'Reject' : 'Reject…'}
        </button>
        {showRun && (
          <button
            type="button"
            className="ct-btn ct-btn-sm ct-btn-ghost"
            onClick={() => {
              select(run.id)
              go('runs')
            }}
          >
            Open run
          </button>
        )}
      </div>

      {rejecting && (
        <input
          className="ct-input"
          autoFocus
          aria-label="Reason, sent to the agent"
          placeholder={tool ? 'Why not (optional, the agent sees it)' : 'What to change (optional, sent back to the agent)'}
          value={reason}
          onChange={(e) => setReason(e.target.value)}
          onKeyDown={(e) => e.key === 'Enter' && decide.mutate(false)}
        />
      )}
      {questions ? (
        <QuestionForm questions={questions} busy={answerIt.isPending || decide.isPending} onSend={(answers) => answerIt.mutate(answers)} />
      ) : details ? (
        <pre className="max-h-64 overflow-auto rounded-[10px] bg-[var(--panel)] p-2.5 text-xs whitespace-pre-wrap [overflow-wrap:anywhere] ct-mono">
          {tool ? describeInput(approval.input) : approval.summary}
        </pre>
      ) : (
        <button type="button" className="self-start text-xs text-ct-text-3 underline underline-offset-2" onClick={() => setDetails(true)}>
          {tool ? 'Show what it wants to do' : 'Show what to approve'}
        </button>
      )}
      {(decide.error ?? answerIt.error) && <p className="text-xs text-ct-failed">{((decide.error ?? answerIt.error) as unknown as AppError).message}</p>}
    </div>
  )
}
