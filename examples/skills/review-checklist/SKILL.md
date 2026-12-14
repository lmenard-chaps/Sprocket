---
name: review-checklist
description: A short checklist for reviewing a change - what to read first, what counts as a finding, and how to report it. Use when a step asks for a review of a branch or a diff.
---

# Review checklist

An example skill. A skill is a folder with a `SKILL.md`: its front matter says when to use it, the rest is what the
agent follows. Sprocket gives it to the steps that list it (`skills: [review-checklist]`).

## Before you read the diff

1. Read what the change is for: the ticket, the pull request's description, or the request.
2. Find the range: `git merge-base HEAD origin/main`, then `git diff <base>..HEAD`.
3. Read the changed files whole when the change is small, and the riskiest ones first when it is large.

## What counts as a finding

- It is about a line the change adds or changes, or about something the change breaks elsewhere.
- You can say what goes wrong, and in which situation.
- It is not a matter of taste, and a formatter or a linter would not catch it.

## How to report

Rank each finding Critical, Important or Minor, with its file and line, what goes wrong and a fix. If the change is
fine, say so in one line.
