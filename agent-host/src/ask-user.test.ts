import assert from 'node:assert/strict'
import { test } from 'node:test'
import { withAnswers } from './ask-user.ts'

const input = { questions: [{ question: 'Which env?', header: 'Env', options: [{ label: 'dev' }, { label: 'prod' }] }, { question: 'Notify the NOC?', options: [] }] }

test("a person's answers go into the question's input", () => {
  // Sprocket's card: one answer per question; a question left out stays unanswered
  assert.deepEqual(withAnswers(input, JSON.stringify({ 'Which env?': 'dev', 'Notify the NOC?': ' yes ', other: 'x' }))?.answers, { 'Which env?': 'dev', 'Notify the NOC?': 'yes' })
  assert.deepEqual(withAnswers(input, JSON.stringify({ 'Which env?': 'prod' }))?.answers, { 'Which env?': 'prod' })
  // Plain text answers every question
  assert.deepEqual(withAnswers(input, 'dev, and yes')?.answers, { 'Which env?': 'dev, and yes', 'Notify the NOC?': 'dev, and yes' })
  assert.equal((withAnswers(input, 'x') as { questions: unknown }).questions, input.questions)
  // Nothing usable: no answer at all, rather than a call that goes through unanswered
  assert.equal(withAnswers(input, undefined), null)
  assert.equal(withAnswers(input, '  '), null)
  assert.equal(withAnswers({}, 'dev'), null)
  // JSON that answers none of the questions is taken as text
  assert.deepEqual(withAnswers(input, '{"a":1}')?.answers, { 'Which env?': '{"a":1}', 'Notify the NOC?': '{"a":1}' })
})
