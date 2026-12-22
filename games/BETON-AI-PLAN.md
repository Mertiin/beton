# Beton AI development kit

Decision record · 21 December 2026 · Single developer, Codex Plus

Optimize for fewer model tokens at equal acceptance quality, then shorter elapsed time. Prefer local CPU/GPU work. Keep instructions and technical documents in English. Discuss decisions with the owner in English unless asked otherwise. Keep this tooling in the repository. No paid API or external service is required for the foundation.

## Local implementation status

Use node xtask.mjs from games on both Windows and Linux. The launcher runs the existing Rust CLI and preserves concurrent Windows invocations. See editor/xtask/README.md for the scenario template, local browser and relay checks, warm benchmarks and offline dashboard. Local workflows gate Pages and lobby deployment on verification. Hosted runner validation and branch settings remain pending. Optional inspection and automation features expose E1 and E2 independently. Browser transport remains outside the approved scope.

## Delivery sequence

| Phase | Deliverable | Acceptance gate |
| --- | --- | --- |
| 0 | Measure the starting state | Record revision, scope, status, time and input/output sizes. Unavailable tokens, cache and cost stay null. Compare the same task and revision before drawing conclusions. |
| 1 | Short instructions and local handoff | A fresh session can recover the game, approved scope, completed work, checks, next action and pending decisions. Alert on a changed revision. Preserve older checkpoints. |
| 2 | Rust CLI and on-demand discovery | Enumerate packages from Cargo metadata. Return bounded game context, current exports, test targets, relevant references and working tree risk. Include staged, unstaged, deleted and untracked paths. |
| 3a | Local verification | Print the plan first. Run native checks and tests, then WASM checks for games with a web entry point. Expand shared changes conservatively. Fail closed on missing inputs, failed checks or empty plans. Preserve a compact local report. |
| 3b | CI gate | Run the same CLI on clean Windows and Linux checkouts with the WASM target. Require PR checks and make deployment depend on checks. Confirm an injected failure blocks release. Requires write access to the repository workflows and branch settings. |
| 4 | Engine automation, subject to owner approval | Test-only inspection, input, fixed stepping, snapshots and bounded diagnostics. Verify that default release builds expose no automation surface and that instrumentation does not change simulation results. |
| 5 | Browser scenarios and game template | Every new game gets a scenario, reproducible seed, browser smoke test and semantic UI checks. Existing games adopt these when next touched. Check real canvas output and browser errors. No native graphical session required. |
| 6 | Multiplayer, bot and performance runs | Two isolated clients against a local relay, ten-minute soak and seed replay. Record frame percentiles, CPU, GPU and memory where available. Report unsupported metrics explicitly. |
| 7 | Independent QA and benchmarks | A separate reviewer uses original acceptance criteria, changed tests and evidence for substantial changes. Detect weakened assertions. Compare accepted tasks, time, interventions, regressions and tokens when available. |
| Later | Local dashboard | Only after reports stabilize. Show current task, recent checks, evidence and available costs without exposing secrets. |

## Operating contract

1. Ask for the game idea. Reuse existing components. Propose a spec with acceptance checks and target platforms. Wait for approval before implementation.
2. Within the approved spec, handle visuals, controls, balance, sound, performance, tests and docs. Keep a living game spec using existing README or design files when possible.
3. Before editing Beton, present one bounded proposal with affected files, API, compatibility, risks, tests and rollback. One approval covers the entire proposal. Ask again for material scope expansion. Continue independent game work while waiting.
4. Save a handoff before a session boundary and after major milestones. Resume only after checking the actual diff. Record a recurring issue next to the relevant test or design decision. Automate repeated mechanical work. Review shared rule changes separately.
5. For larger tasks, send only original requirements, changed scope and evidence to independent QA. Stop repeated failures after two identical results without a new hypothesis. Leave a checkpoint when blocked. Never treat a skipped check as success.
6. Only commit task-owned changes after all applicable checks and approvals. Do not mix in unrelated local work. No unattended publication. A checkpoint supports manual continuation and does not schedule another session or bypass quota limits.

## E1 — approved on 21 December 2026 for read-only inspection

Scope E1 is read-only inspection. Add an opt-in development feature in crates/beton, an inspection module and a narrow Session accessor. Return a bounded snapshot of entity IDs, component names, scene and available timing counters. Avoid arbitrary component payloads, networking, state mutation and input injection. Use existing World and ComponentRegistry interfaces where possible. If these cannot support the feature without changing public contracts, return a revised proposal.

Acceptance requires native and WASM compilation with the feature off and on, deterministic snapshot tests, a size limit and identical state before and after reads. Check default exports and plugin compatibility. Roll back by removing the opt-in module, accessor and feature. Input, stepping and browser transport belong to a later proposal.

## E2 — approved locally on 22 December 2026

The independent automation feature enables FrameInput and Session::step_fixed. Reuse the same update path, input methods and session fields as normal play. Recompute UI hit rectangles for the next update when presentation is omitted. No transport, wall-clock scheduling, network isolation or game-specific hooks are included.

Use a fresh session per replay. Keep the step constant and supply all input as an ordered event slice per frame. Validate the entire frame before boot or mutation. Wall-clock stepping still reads the host clock. A fixed step only controls engine time and input. External resources, game RNG and network traffic remain the caller's responsibility.

The engine and editor plans cover native tests, WASM and plugin reload. The release API probe checks both feature boundaries independently. Run the separate offscreen test on a machine with a GPU adapter. See editor/xtask/README.md. To roll back E2 remove the automation module, gated exports and feature, inline update_frame back into step, and remove E2-specific probes. Preserve inspection and the normal editor tests.

## Measurement protocol

Start with existing deterministic cases such as Meridian replay, Burrow same-seed simulation and editor reload. Use isolated copies at the same revision, identical fixtures and independent checks. Record tool versions and cold or warm caches. Compare median elapsed time and returned bytes separately from provider token counts. Do not estimate subscription costs from bytes. Store no raw prompts, credentials, response bodies or source dumps in reports.
