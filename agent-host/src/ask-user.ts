// An agent's question to a person (Claude Code's AskUserQuestion tool). It goes to the core as a tool ask like any
// other; the person's answer comes back as the approval's message, and is put into the tool's input, where Claude
// Code reads it.

export const ASK_USER = 'AskUserQuestion'

/** The questions of an AskUserQuestion call, as far as they can be read. */
function questionsOf(input: unknown): string[] {
  const list = input && typeof input === 'object' ? (input as { questions?: unknown }).questions : undefined
  if (!Array.isArray(list)) return []
  return list.flatMap((q) => (q && typeof q === 'object' && typeof (q as { question?: unknown }).question === 'string' ? [(q as { question: string }).question] : []))
}

/**
 * The call's input with the person's answers in it. `message` is what the approval was given: a JSON object, question
 * to answer (what Sprocket's card sends), or plain text, which answers every question (what another client may send).
 * No usable answer: null, and the call is refused instead of going through unanswered.
 */
export function withAnswers(input: unknown, message: string | undefined): Record<string, unknown> | null {
  const questions = questionsOf(input)
  const text = message?.trim()
  if (!questions.length || !text) return null
  let answers: Record<string, string> | null = null
  try {
    const parsed: unknown = JSON.parse(text)
    if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) {
      answers = {}
      for (const q of questions) {
        const a = (parsed as Record<string, unknown>)[q]
        if (typeof a === 'string' && a.trim()) answers[q] = a.trim()
      }
      if (!Object.keys(answers).length) answers = null
    }
  } catch {
    // Plain text
  }
  answers ??= Object.fromEntries(questions.map((q) => [q, text]))
  return { ...(input as Record<string, unknown>), answers }
}
