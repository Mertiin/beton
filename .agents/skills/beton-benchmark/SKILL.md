---
name: beton-benchmark
description: Measure warm Beton test timings, browser frame intervals or compare performance evidence across comparable local runs.
---

# Beton benchmark

Read `games/AGENTS.md` from the repository root. Run commands from `games/` unless indicated otherwise.

Read the measurement protocol in `BETON-AI-PLAN.md`. Record revision, working changes, toolchain, profiles, fixtures and cache conditions. Avoid competing builds during timed runs.

Run `node editor/xtask/benchmark.mjs` for the current tree. For a verified disposable checkout use `node editor/xtask/benchmark.mjs --checkout ci-XXXXXX` with the actual generated directory ID and matching profile settings. See `editor/xtask/README.md` for prerequisites. The runner warms each test once and records three samples for Meridian replay, Burrow reproducibility and editor reload.

Report medians and returned bytes per case. For rendering questions use the browser scenario's frame percentiles and process metrics separately. Leave unavailable GPU, memory, token and cost data unknown. Compare like-for-like runs only. Refresh the local overview with `node editor/xtask/dashboard.mjs` when useful.
