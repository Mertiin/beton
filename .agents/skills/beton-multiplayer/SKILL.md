---
name: beton-multiplayer
description: Verify Burrow multiplayer with two isolated local clients, a loopback relay soak or a recorded duel replay. Use for synchronization and disconnect issues.
---

# Beton multiplayer

Read `games/AGENTS.md` from the repository root. Run commands from `games/` unless indicated otherwise.

Use `node xtask.mjs context burrow`. For replay only, run `node editor/xtask/replay.mjs burrow-RECORDING_ID` with the actual recording ID from a local browser report. No server is needed.

For live checks verify the ws dependency in burrow/relay and use its lockfile with `npm ci` there if needed. Keep clients on loopback. For a browser duel rebuild Burrow as described in `editor/xtask/README.md`, ensure port 8147 is free, then run `node editor/xtask/browser-check.mjs burrow --duel`. The runner starts its own relay. Check shared seed, matched frames, simultaneous input and replay_verified.

For a ten-minute protocol soak run `node editor/xtask/relay-check.mjs 600`. Label shorter probes with their actual duration. Report peer disconnection, frame count and p95 interval separately from the browser result. Native replay compares selected simulation state. It cannot prove live WASM memory equality. Keep room codes private.
