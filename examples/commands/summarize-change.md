---
description: Summarize the changes of the current branch against the main branch, for someone who has not read them.
---

# Summarize a change

An example command. A command is one `.md` file, named after what it does. Sprocket gives it to the steps that list it
(`commands: [summarize-change]`), and the step's agent runs it with the Skill tool.

1. Find the range: `git merge-base HEAD origin/main`, then `git log --oneline <base>..HEAD` and `git diff --stat <base>..HEAD`.
2. Read the diff of the files that carry the change. Skip generated files and lock files.
3. Write the summary:
   - One sentence on what the change does and why.
   - What changed, grouped by purpose, not by file. Three to six lines.
   - What a reviewer should look at first, and anything left undone.

Change no file and run no command that changes the repository.
