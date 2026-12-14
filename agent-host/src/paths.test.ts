import { test } from 'node:test'
import assert from 'node:assert/strict'
import { editsInFolder, outsideFolder } from './paths.ts'

const CWD = process.platform === 'win32' ? 'C:\\work\\shop' : '/work/shop'

test('reading inside the folder is fine', () => {
  for (const [tool, input] of [
    ['Read', { file_path: 'src/app.ts' }],
    ['Read', { file_path: `${CWD}/src/app.ts` }],
    ['Grep', { pattern: 'TODO', path: 'src', glob: '*.ts' }],
    ['Grep', { pattern: 'TODO' }],
    ['Glob', { pattern: '**/*.yaml' }],
    ['Bash', { command: 'cat /etc/passwd' }],
  ] as const) {
    assert.equal(outsideFolder(tool, input, CWD), null, `${tool} ${JSON.stringify(input)}`)
  }
})

test('reading outside it is refused', () => {
  for (const [tool, input] of [
    ['Read', { file_path: '../other/secret' }],
    ['Read', { file_path: '/etc/passwd' }],
    ['Read', { file_path: 'C:/Users/me/.ssh/id_rsa' }],
    ['Read', { file_path: '~/.claude/.credentials.json' }],
    ['Grep', { pattern: 'key', path: '..' }],
    ['Glob', { pattern: '../../**/*.pem' }],
    ['Glob', { pattern: '/home/**/id_rsa' }],
    ['Grep', { pattern: 'x', glob: '../**' }],
  ] as const) {
    assert.notEqual(outsideFolder(tool, input, CWD), null, `${tool} ${JSON.stringify(input)}`)
  }
})

test('an edit in the folder is told apart from one outside it or in what runs on its own', () => {
  for (const [tool, input] of [
    ['Edit', { file_path: `${CWD}/src/app.ts` }],
    ['Write', { file_path: 'src/new.ts' }],
    ['NotebookEdit', { notebook_path: 'a.ipynb' }],
  ] as const) {
    assert.equal(editsInFolder(tool, input, CWD), true, `${tool} ${JSON.stringify(input)}`)
  }
  for (const [tool, input] of [
    ['Edit', { file_path: '../other/app.ts' }],
    ['Write', { file_path: '/etc/passwd' }],
    ['Write', { file_path: '~/.bashrc' }],
    ['Edit', { file_path: `${CWD}/.git/hooks/pre-commit` }],
    ['Write', { file_path: '.claude/settings.json' }],
    ['Edit', { file_path: 'src/../.GIT/config' }],
    ['Edit', {}],
    ['Read', { file_path: 'src/app.ts' }],
    ['Bash', { command: 'echo a > b' }],
  ] as const) {
    assert.equal(editsInFolder(tool, input, CWD), false, `${tool} ${JSON.stringify(input)}`)
  }
})
