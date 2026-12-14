import assert from 'node:assert/strict'
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { makeSkillPlugin, removeSkillPlugin } from './skills.ts'

test('a step with skills gets a plugin with a copy of each, removed after', () => {
  const at = mkdtempSync(join(tmpdir(), 'skills-test-'))
  const folder = join(at, 'Plain Style')
  mkdirSync(join(folder, 'refs'), { recursive: true })
  writeFileSync(join(folder, 'SKILL.md'), '---\nname: plain-style\n---\nWrite plainly.\n')
  writeFileSync(join(folder, 'refs', 'more.md'), 'More')

  assert.equal(makeSkillPlugin([], [], at), null)
  writeFileSync(join(at, 'scloud-commit.md'), 'Commit $ARGUMENTS')
  const root = makeSkillPlugin([{ name: 'plain-style', path: folder, description: null }], [{ name: 'scloud-commit', path: join(at, 'scloud-commit.md'), description: null }], at)
  assert.ok(root)
  assert.equal(JSON.parse(readFileSync(join(root, '.claude-plugin', 'plugin.json'), 'utf8')).name, 'sprocket-skills')
  assert.equal(readFileSync(join(root, 'skills', 'plain-style', 'refs', 'more.md'), 'utf8'), 'More')
  assert.equal(readFileSync(join(root, 'commands', 'scloud-commit.md'), 'utf8'), 'Commit $ARGUMENTS')
  removeSkillPlugin(root)
  assert.ok(!existsSync(root))

  // A folder that's gone: says which, and leaves nothing behind
  assert.throws(() => makeSkillPlugin([{ name: 'gone', path: join(at, 'gone'), description: null }], [], at), /The skill gone can't be copied/)
  assert.throws(() => makeSkillPlugin([], [{ name: 'gone', path: join(at, 'gone.md'), description: null }], at), /The command gone can't be copied/)
})
