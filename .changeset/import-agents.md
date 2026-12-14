---
"sprocket": minor
---

Agent types can be imported: Agents › Import… takes files, Import folder… a whole folder such as `.claude/agents`. A Claude Code agent (`.md`) becomes an agent type that follows its file: its description, tools, instructions and model (when the file names one) are read again each time Sprocket loads its agent types, so a change to the file reaches Sprocket. When to ask, MCP servers and limits are set in Sprocket. An agent file can also say them itself, under a `sprocket:` key (`ask`, `mcp`, `allowBash`, `board`, `colleagues`) that Claude Code ignores. Unlink makes it an ordinary agent type. A Sprocket agent type (`.yaml`) is copied.

Workflows can be imported the same way (Workflows › Import… or Folder…): a workflow follows its `.yaml` file and takes its changes as its next version. Where its nodes are placed and which triggers are on stay Sprocket's (its triggers start off); the rest is changed in the file, or after Unlink.

Sprocket no longer writes example agent types and workflows into empty folders: they start empty.
