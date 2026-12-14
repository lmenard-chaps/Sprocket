# Sprocket examples

Sprocket starts empty: no agent type, no workflow, no skill, no command. These are examples to import and change.
They are a download of every release (`Sprocket-examples.zip`), and live in the repository under `examples/`.

| Folder | What is in it | Import it from |
|---|---|---|
| `agents/` | 12 agent types: planner, builder, fixer, reviewers, notifier and others | Agents › Agents › Import › Folder… |
| `skills/` | 1 skill: `review-checklist` | Agents › Skills › Import › Folder… |
| `commands/` | 1 command: `summarize-change` | Agents › Commands › Import › Folder… |
| `workflows/` | 12 workflows: fix a bug, build a feature, review a pull request and others | Workflows › Import › Folder… |

Import in that order. A workflow imported before its agent types says which ones it misses until they are there.

## Before you import

- **Unzip somewhere that stays.** Workflows, skills and commands are followed, not copied: Sprocket reads these files
  each time, and an edit to a file is an edit to what runs. Agent types (`.yaml`) are copied into Sprocket.
- **Nothing is written over.** An agent type, workflow, skill or command whose name is taken is left out, with why.

## Make them yours

- Several agent types name MCP servers (`Atlassian2`, `github`, `scloud-metaapi`). Set the ones you have in
  Claude Code, in each agent type's editor. An agent type with a server you don't have still loads.
- The two ops workflows (`run-an-ops-task`, `investigate-infrastructure`) and their agent types are written for one
  team's infrastructure. Read them as an example of an approval before every command, not as something to run.
- `check-a-change` is the smallest example of a step with `skills:`, `commands:` and its own `model:`.

The file formats are described in the reference: <https://github.com/lmenard-chaps/Sprocket/blob/main/doc/REFERENCE.md>.
