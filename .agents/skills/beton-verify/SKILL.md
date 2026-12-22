---
name: beton-verify
description: Plan and run Beton Cargo checks for a package, changed files or the full workspace. Diagnose failures and report coverage.
---

# Beton verify

Read `games/AGENTS.md` from the repository root. Run commands from `games/` unless indicated otherwise. Replace GAME with the actual package name.

Use `node xtask.mjs impact` to choose scope. Run `node xtask.mjs plan GAME` before `node xtask.mjs verify GAME`. Replace GAME with `tool`, `--changed` or `--all` as appropriate. For a branch diff append the same merge-base SHA after --changed in both commands. Use --all for shared or uncertain changes. An empty plan gives no evidence.

For CLI changes include `node --test editor/xtask/launcher.test.mjs`. For broad runs check the Python and WASM prerequisites and disposable checkout instructions in `editor/xtask/README.md`. Build scripts can rewrite asset indexes.

Read the returned report from the repository root. Exit 1 indicates failed checks and 2 a CLI error. Identify the first failure, skipped steps and any zero-test gaps. Distinguish WASM compilation from browser play. Run the relevant browser and local multiplayer scenarios for web changes.
