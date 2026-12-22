---
name: beton-create-game
description: Design or scaffold a new game in the Beton Rust workspace, from a brief proposal through a playable, tested package.
---

# Beton create game

Read `games/AGENTS.md` from the repository root. Run commands from `games/` unless indicated otherwise. Replace GAME with the actual package name.

Start with `node xtask.mjs index` and `node xtask.mjs capabilities`. Ask for a missing idea or platform only when needed. Use `node xtask.mjs context GAME` on a relevant existing package before exploring examples.

Propose the core loop, controls, win or loss condition, platforms and visible acceptance checks. Obtain approval before implementing a new spec. Reuse an already approved spec. Keep engine extensions separate and obtain scoped approval before changing crates/beton.

Create a direct games/GAME package matching its directory name. The workspace glob already includes it. Match a web entry's binary name to the package. Keep deterministic simulation testable separately from rendering. Adapt `editor/xtask/scenario-template.md` in the game's README with a seed, input sequence and observable result.

Run `node xtask.mjs plan GAME` and `node xtask.mjs verify GAME`. Check impact, browser output and local multiplayer as applicable. Give the user a launch command and report unmet acceptance checks.
