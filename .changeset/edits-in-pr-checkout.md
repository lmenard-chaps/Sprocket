---
"sprocket": patch
---

On a pull request, an agent type set to ask **Never** no longer asks before editing a file of the checkout (`Edit`, `Write`, `NotebookEdit`): a fixer can do its work. Everything else it did there stays as it was: shell commands follow `permissions.yaml`, MCP tools that change something and edits outside the checkout still ask, and so do edits in the checkout's `.git` and `.claude` folders, where its code could run on its own. Rebuild the agent host (`npm run host:build`) first.
