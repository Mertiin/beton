---
name: beton-review
description: Review Beton changes independently against the approved spec, acceptance checks and evidence. Look for regressions and weakened tests.
---

# Beton review

Read `games/AGENTS.md` from the repository root. Run commands from `games/` unless indicated otherwise. Replace GAME with the actual package name.

Find the requested revision range or inspect staged, unstaged and untracked work with Git. Identify the original acceptance criteria from the game README or approved plan. Use `node xtask.mjs context GAME` and `node xtask.mjs impact` with the appropriate base to bound the review.

Compare implementation and test changes. Look for removed assertions, changed fixtures, timing or input regressions, feature leakage and missing web or multiplayer evidence. Match reports to the relevant revision and working tree. Verify any suspected defect with a focused plan and reproducer when feasible.

Lead with actionable findings ordered by severity. Include file and line, trigger, consequence and evidence. Identify untested paths and distinguish confirmed defects from risks. State when no defects were found. Keep review-only requests free of source edits and do not claim independent validation of your own implementation.
