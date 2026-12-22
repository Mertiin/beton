---
name: beton-debug
description: Reproduce a Beton runtime bug, isolate simulation or input divergence, or inspect a Session with the optional inspection and automation features.
---

# Beton debug

Read `games/AGENTS.md` from the repository root. Run commands from `games/` unless indicated otherwise. Replace GAME with the actual package name.

Start with `node xtask.mjs context GAME` and a minimal reproducible case. Capture seed, tick, inputs, expected state and first observed divergence. Check `BETON-AI-PLAN.md` and the inspection section of `editor/xtask/README.md` for the supported API.

Enable only the needed features for the diagnostic build. With inspection, compare bounded `Session::inspect_json(&registry)` snapshots and check truncation flags. For automation, use a fresh session per replay, a constant dt in (0, 0.1] seconds and at most 256 ordered FrameInput events per `step_fixed`. Empty batches retain held keys. Control external randomness and networking separately.

Check feature isolation with `node editor/xtask/check-inspection.mjs` when relevant. The offscreen replay test in the README needs a GPU adapter. Keep defaults unchanged. Obtain scoped approval for engine edits. Verify a fix with the reproducer and the affected package plan.
