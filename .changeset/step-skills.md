---
"sprocket": minor
---

Agent steps can be given skills. Import Claude Code skill folders in Agents › Skills (one skill's folder, or a folder of them such as `.claude/skills`), then pick them in an agent step's inspector. When the step starts, its agent gets those skills, read from their folders as they are then, and its prompt names them. A skill that isn't in Sprocket any more, or whose folder is gone, fails the step and says which.

A step that lists skills or commands gets only those: the ones in `~/.claude` are left out of its session. An agent step can also name its own model (`model: haiku`), over its agent type's.

An agent's question to you (`AskUserQuestion`) now shows as a card with its options: the run waits for your answer, which goes back to the agent.

Agents, Skills and Commands each have their tab on the Agents screen. A skill or a command opens beside its list to edit its text: Save writes its own file, the one Claude Code reads, and leaves a file changed elsewhere alone. The Import menu opens above its button when the window ends under it.

Commands too: import Claude Code command files (`.md`, or a folder such as `.claude/commands`) in Agents › Commands, and give them to an agent step, whose agent runs them with their arguments.
