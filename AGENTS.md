# AGENTS.md

This file provides guidance to coding agents when working with code in this repository.

**For prerequisites and local development commands, see [Development in README.md](./README.md#development).**

## Rules

### Language

English is the official language of this repository. Everything in it must be written in English (code, comments, docs, commit messages), with one exception:

- **Prompt conversations**: reply in the language the user writes in.

### Git

- **Never run git commands on your own**: no `git add`, `git commit` or `git push`. Run them only when the developer explicitly asks.
- When asked to commit, apply the [`conventional-commits`](./.agents/skills/conventional-commits/SKILL.md) skill. Commitlint validates the message in the `commit-msg` hook and rejects malformed messages.

## Platform validation

Manual testing has verified real pointer movement on Linux.

## Skills

| Skill | When to apply |
| --- | --- |
| [`conventional-commits`](./.agents/skills/conventional-commits/SKILL.md) | Writing a commit message that complies with Conventional Commits and the project's commit tooling. |

Skills live in `.agents/skills/`. After adding or removing one, add or remove its row here and run `pnpm skills:sync` to update the links in `.claude/skills/`. Claude Code discovers the same skill through `.claude/skills/conventional-commits`.
