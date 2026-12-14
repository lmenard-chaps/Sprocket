import assert from 'node:assert/strict'
import { test } from 'node:test'
import { flag, guard, unsavedWhat, useUnsavedStore } from './unsaved.ts'

const state = () => useUnsavedStore.getState()

test('does it at once when nothing is unsaved', () => {
  let done = 0
  guard(() => done++)
  assert.equal(done, 1)
  assert.equal(state().pending.length, 0)
})

test('asks first when an editor has unsaved edits, and does it only if they are dropped', () => {
  let done = 0
  flag('editor', "This workflow has changes that aren't saved.")
  guard(() => done++)
  assert.equal(done, 0)
  assert.equal(state().pending.length, 1)
  assert.equal(unsavedWhat(state().flags), "This workflow has changes that aren't saved.")

  state().stay()
  assert.equal(done, 0)
  assert.equal(state().pending.length, 0)

  // Staying keeps the edits counted: the next try asks again
  guard(() => done++)
  assert.equal(done, 0)
  state().drop()
  assert.equal(done, 1)
  assert.equal(state().pending.length, 0)
  flag('editor', null)
})

test('two things done by one handler both wait, and both are done in order', () => {
  const done: string[] = []
  flag('editor', 'Edits')
  guard(() => done.push('select'))
  guard(() => done.push('go'))
  assert.deepEqual(done, [])
  state().drop()
  assert.deepEqual(done, ['select', 'go'])
  flag('editor', null)
})

test('what is agreed to asks nothing again, and an editor still there still counts', () => {
  let inner = 0
  flag('editor', 'Edits')
  guard(() => guard(() => inner++))
  state().drop()
  assert.equal(inner, 1)
  // The editor did not go away: its edits are still asked about
  guard(() => inner++)
  assert.equal(inner, 1)
  state().stay()
  flag('editor', null)
})

test("one editor going away leaves another's edits counted", () => {
  flag('a', 'A')
  flag('b', 'B')
  flag('a', null)
  assert.equal(unsavedWhat(state().flags), 'B')
  flag('b', null)
  assert.equal(unsavedWhat(state().flags), null)
})
