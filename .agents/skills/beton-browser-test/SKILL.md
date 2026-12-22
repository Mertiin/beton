---
name: beton-browser-test
description: Build and smoke-test a Beton web game in local Chromium. Check rendering, controls, console errors and screenshot evidence for Meridian, Burrow or another web package.
---

# Beton browser test

Read `games/AGENTS.md` from the repository root. Run commands from `games/` unless indicated otherwise. Replace GAME with the actual package name.

Use `node xtask.mjs context GAME` to confirm a web entry. Check Node, Playwright, Chrome, Trunk and WASM prerequisites in `editor/xtask/README.md`. Rebuild after relevant source changes. The runner accepts stale output.

From the game directory run `trunk build --dist ABSOLUTE_OUTPUT` where ABSOLUTE_OUTPUT is the resolved path to games/editor/xtask/target/web/GAME inside this checkout. Return to games and run `node editor/xtask/browser-check.mjs GAME`. Preserve the runner's external request blocking.

Inspect the JSON and matching screenshot under `editor/xtask/state/browser`. Confirm the relevant control changed, check errors and compare the visible result with the spec. Meridian exercises survey, repeat and dispatch. Burrow opens and dismisses its lobby. For other games distinguish a canvas smoke check from a semantic scenario. Report the evidence path and any missing assertions.
