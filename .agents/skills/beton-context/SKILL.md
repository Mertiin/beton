---
name: beton-context
description: Map a Beton game or editor package, engine exports, dependencies, relevant files and change impact before exploring or explaining code.
---

# Beton context

Read `games/AGENTS.md` from the repository root. Run commands from `games/` unless indicated otherwise. Replace GAME with the actual package name.

Resolve GAME with `node xtask.mjs index` when needed. Start with `node xtask.mjs context GAME`. Open only the relevant references from that output. Use `node xtask.mjs capabilities` to check engine exports and their feature guards.

Use `node xtask.mjs status` for local work and `node xtask.mjs impact` for affected packages. For branch comparisons pass the actual merge-base commit to impact. Check the intended remote first because origin and github can differ here.

Summarize entry points, local dependencies, tests, relevant design decisions and shared risk. Distinguish current implementation from planned features. Keep an informational request read-only.
