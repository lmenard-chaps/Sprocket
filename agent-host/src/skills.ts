// Skills and commands a step was given: their folders and files are copied into a plugin of the session's own,
// loaded with the SDK's `plugins` option, where the agent calls them with the Skill tool. Copied at each start, so a
// session gets what they say now; removed when it ends.
import { cpSync, mkdirSync, mkdtempSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import type { SkillRef } from './protocol.ts'

/** The plugin's name: its skills are `sprocket-skills:<name>` */
export const SKILLS_PLUGIN = 'sprocket-skills'

/** Makes the session's plugin with the skills and commands in it; none: null. One that can't be copied throws, saying which. */
export function makeSkillPlugin(skills: SkillRef[], commands: SkillRef[] = [], base = tmpdir()): string | null {
  if (!skills.length && !commands.length) return null
  mkdirSync(join(base, 'sprocket-skills'), { recursive: true })
  sweep(join(base, 'sprocket-skills'))
  const root = mkdtempSync(join(base, 'sprocket-skills', 'job-'))
  try {
    mkdirSync(join(root, '.claude-plugin'))
    writeFileSync(join(root, '.claude-plugin', 'plugin.json'), JSON.stringify({ name: SKILLS_PLUGIN, version: '1.0.0', description: "The skills Sprocket gave this step" }))
    for (const s of skills) {
      try {
        cpSync(s.path, join(root, 'skills', s.name), { recursive: true, dereference: true })
      } catch (error) {
        throw new Error(`The skill ${s.name} can't be copied from ${s.path}: ${String(error)}`)
      }
    }
    if (commands.length) mkdirSync(join(root, 'commands'))
    for (const c of commands) {
      try {
        cpSync(c.path, join(root, 'commands', `${c.name}.md`), { dereference: true })
      } catch (error) {
        throw new Error(`The command ${c.name} can't be copied from ${c.path}: ${String(error)}`)
      }
    }
    return root
  } catch (error) {
    removeSkillPlugin(root)
    throw error
  }
}

/** What a host stopped mid-session left behind: plugins over a day old */
function sweep(dir: string) {
  for (const name of readdirSync(dir)) {
    try {
      const path = join(dir, name)
      if (Date.now() - statSync(path).mtimeMs > 24 * 3600 * 1000) rmSync(path, { recursive: true, force: true })
    } catch {
      // In use, or gone already: the next one tries again
    }
  }
}

export function removeSkillPlugin(root: string | null) {
  if (root) rmSync(root, { recursive: true, force: true })
}
