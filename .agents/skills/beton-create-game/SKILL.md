---
name: beton-create-game
description: Design or scaffold a new game in the Beton Rust workspace, from a standalone HTML proposal through a playable, tested package.
---

# Beton create game

Read `games/AGENTS.md` from the repository root. Run commands from `games/` unless indicated otherwise. Replace GAME with the actual package name.

Start with `node xtask.mjs index` and `node xtask.mjs capabilities`. Ask for a missing idea or platform only when needed. Use `node xtask.mjs context GAME` on a relevant existing package before exploring examples.

## Present the proposal in HTML

Before asking for approval of a new spec, write a standalone HTML file using the proposal content. Use the user's requested location, or default to `games/editor/xtask/target/proposals/GAME.html` relative to the repository root. Create the parent directory if necessary. This default keeps the draft outside the game package and inside the repository's ignored tool outputs.

Include the game concept, core loop, controls, win or loss condition, target platforms and observable acceptance checks. Use semantic headings and readable inline CSS so the file opens directly in a browser without a server or external assets. Escape user-provided text in HTML. Update the same proposal when the user asks for revisions.

Confirm the file exists and link to it using its absolute local path in the response. Ask for approval after presenting the file. A chat summary or HTML code block alone does not satisfy this step.

## Implement the approved spec

Reuse an already approved spec. Keep engine extensions separate and obtain scoped approval before changing crates/beton.

Create a direct games/GAME package matching its directory name. The workspace glob already includes it. Match a web entry's binary name to the package. Keep deterministic simulation testable separately from rendering. Adapt `editor/xtask/scenario-template.md` in the game's README with a seed, input sequence and observable result.

Run `node xtask.mjs plan GAME` and `node xtask.mjs verify GAME`. Check impact, browser output and local multiplayer as applicable. Give the user a launch command and report unmet acceptance checks.
