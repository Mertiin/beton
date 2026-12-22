# Local Beton tools

Run from games/ with Node.js 22+. Requires Git, Cargo, a native toolchain and the wasm32-unknown-unknown target for web checks. The first build needs the locked serde_json dependencies locally or access to Cargo's registry. This independent workspace sits below editor because the parent Cargo workspace treats each direct games/ directory as a package. Its manifest and lockfile do not change the game dependency graph.

```sh
node xtask.mjs status
node xtask.mjs index
node xtask.mjs capabilities
node xtask.mjs context meridian
node xtask.mjs impact
node xtask.mjs plan meridian
node xtask.mjs verify meridian
node xtask.mjs report
node xtask.mjs plan tool
node xtask.mjs verify tool
node --test editor/xtask/launcher.test.mjs
```

All commands return one JSON object on stdout. Errors return exit code 2, failed verification returns 1, success returns 0. Cargo may also write diagnostics to stderr. The Rust executable can be run directly after building with cargo build --locked --manifest-path editor/xtask/Cargo.toml. Rebuild after moving the checkout.

The launcher uses only Node built-ins. Run the same command in Windows and Linux terminals. From another directory, pass the path to xtask.mjs. Use a current stable Rust toolchain with Cargo host-tuple support. The editor's Stylo dependency also requires Python 3 on PATH or PYTHON3 pointing at its executable. On Ubuntu install the native libraries listed in .github/workflows/verify.yml. The optional Git merge-base example below uses POSIX shell syntax.

If Windows resolves python.exe to an unusable WindowsApps alias, point PYTHON3 at the installed interpreter for the current PowerShell session. For example, with Python 3.14 installed by Python Install Manager:

```powershell
$env:PYTHON3 = (Resolve-Path "$HOME/AppData/Local/Python/pythoncore-3.14-64/python.exe" -ErrorAction Stop).Path
& $env:PYTHON3 --version
node xtask.mjs verify --all
```

## Selection

Use plan before verify. A named package selects only that package. The tool scope runs the standalone tests. Use --changed with an optional base commit for the working tree plus untracked files. Use the actual merge base for PRs. --all selects the whole workspace and tool. An empty plan fails closed. Example:

```sh
base=$(git merge-base HEAD origin/main) && node xtask.mjs plan --changed "$base"
```

The index is rebuilt from local Cargo metadata. Package directories must match package names. A game index.html selects a WASM binary of the same name. The engine is checked as a WASM library and tested with physics. Local dependencies expand transitively. Editor and sample_game are paired, as are worms, worms-lobby and minesweeper. Shared engine, root manifests and unknown non-document paths expand to all packages. Changes in a package, including its docs, select that package. No historical coverage inference is attempted.

Native checks use cargo check --all-targets and cargo test. WASM checks compile the game entry point. These checks do not build a Trunk site or play the game. Existing game build scripts may write source asset indexes. Use disposable worktrees for wide runs. Cached outputs under target/checks are isolated per package for focused runs and shared across game packages for multi-package runs and may use substantial disk space. Commands run sequentially and stop on first failure. Counts sum successful Rust test harness summaries, including separate feature runs. Zero tests do not establish behavior coverage.

## Checkpoints

```sh
node xtask.mjs handoff meridian 'Approved scope' 'Completed work' 'Tests and gaps' 'Next action' 'Pending decisions'
node xtask.mjs resume meridian
node xtask.mjs resume
```

Quote all five text fields. Use "none" for an empty decision list. Each field is limited to 600 UTF-8 bytes. Checkpoints and reports are append-only local JSON files in ignored state/handoffs and state/reports. Resume reads the most recent matching checkpoint and compares HEAD. Uncommitted changes can still differ at the same HEAD. Review them before continuing. These files stay in the current worktree. No scheduler or quota monitor runs.

## Browser and relay

Use Node 22.14 or newer with Playwright and Chrome installed. Resolve Playwright locally or via NODE_PATH. BETON_BROWSER can select another installed Chromium channel. Run Trunk from each game directory and point --dist at an absolute path under games/editor/xtask/target/web/GAME. Keep CARGO_TARGET_DIR inside a writable build directory. Rebuild whenever the game changes. The runner does not check build freshness.

```sh
node editor/xtask/browser-check.mjs meridian
node editor/xtask/browser-check.mjs burrow
node editor/xtask/browser-check.mjs burrow --duel
node editor/xtask/relay-check.mjs 600
node editor/xtask/benchmark.mjs
node editor/xtask/dashboard.mjs
```

The browser runner serves files in memory, blocks external requests and allows only the dedicated local Burrow socket in duel mode. Reserve port 8147 for the duel. The separate relay soak uses an ephemeral loopback port. Its clients compare input streams and peer departure.

The browser duel saves the shared opening frames, seed and weapon bank under state/replays. It automatically runs the native Burrow test against that recording after closing Chrome. To repeat offline, run `node editor/xtask/replay.mjs burrow-RECORDING_ID` using the replay field from the browser report. The test compares selected simulation state after each input pair. It does not inspect live WASM memory. The default Cargo test uses a separate fixed capture in burrow/src.

Browser intervals measure requestAnimationFrame scheduling. CPU time sums Chrome process counters over 30 intervals and is null when the process set changes or counters are unavailable. JS heap and main-thread task time are partial measurements. GPU time and total memory are unavailable.

Use scenario-template.md for new games. Open state/dashboard.html locally after regenerating it. Screenshots, reports and handoffs are private to the checkout. The benchmark warms each test once, then takes three samples. It rejects a missing test. Use --snapshot only with a disposable copy of the current source under target/regression, preserving the original Git revision. Compare identical profiles and fixtures on an idle machine.

## Disposable Windows verification

Run `node editor/xtask/local-checkout.mjs` from games. The script creates an independent Git repository under the root target directory. It copies tracked build inputs as they currently exist, including edits and omissions, and selected untracked game, engine, tool and workflow files. The temporary commit has no remote. The original index and branch stay unchanged.

Review the printed manifest's extra paths. They are local inputs that a checkout of the original HEAD would lack. The tree ID identifies the tested source bytes. The disposable revision is unrelated to the original Git history. This does not test a PR or authorize publishing any files. Local reports, builds and installed Node dependencies are excluded.

From the returned checkout's games directory, run the launcher tests, plan and verify commands shown in the workflow. Use the same Python environment as above. Set CARGO_PROFILE_DEV_DEBUG and CARGO_PROFILE_TEST_DEBUG to 0 for parity with hosted checks. An isolated build has an empty Cargo target directory and can use several GB. The repository and build outputs remain under target for inspection.

After verification completes, return to the original games directory. Use `node editor/xtask/benchmark.mjs --checkout ci-XXXXXX` with the generated directory name and the same profile settings. This uses the isolated workspace cache, rejects a dirty copy and records its local revision in the original dashboard's benchmark directory.

## Inspection checks

The editor plan runs hot_reload with beton/inspection and beton/automation separately after the normal editor checks. From games run `node editor/xtask/check-inspection.mjs` to check release metadata on the host and wasm32. Downstream probes must accept inspect_json only with inspection, and step_fixed and FrameInput only with automation. Each missing item must produce the expected diagnostic. This check does not exercise a GPU.

For E2 enable the automation feature on beton. Start a fresh session and use a fixed dt in (0, 0.1] seconds. Each step accepts up to 256 ordered events. It clears edges and scroll, retains held keys and buttons and updates UI layout without presenting. Avoid mixing this with real-time steps or external input.

```rust
use beton::{FrameInput, Key};
let dt = 1.0 / 60.0;
session.step_fixed(&mut game, dt, &[FrameInput::Key(Key::KeyA, true)])?;
session.step_fixed(&mut game, dt, &[])?;
session.step_fixed(&mut game, dt, &[FrameInput::Key(Key::KeyA, false)])?;
```

The following test requires a local GPU adapter. It runs separately from the portable suite and checks boot, invalid input, time, held keys, UI clicks and replay equality without a window.

```sh
cargo test --locked -p beton --lib --features automation,inspection fixed_session_replays_identically -- --ignored
```

## CI handoff

The local .github/workflows/verify.yml runs on PRs and is called by Pages and the lobby workflow before release. Include the CLI, game packages, engine sources, manifests, lockfiles and workflows together in a reproducible revision before using hosted checks. Local results alone cannot establish that a clean checkout works.

From games, run node editor/xtask/prepare-ci.mjs. When verify.yml exists, this checks that the combined patch can be reversed without changing files. When absent, it checks forward application. A partial installation fails. The script writes target/ci.patch after a successful check. Keep verify.yml.example and release-gates.patch in sync with the workflows.

On an isolated branch, dispatch **Verify Beton** directly with inject_failure enabled. The temporary test should fail with intentional_gate_failure on both runners. The gate-marker job must be skipped. Dispatch the same workflow with the option off and require both runners and the marker to pass. Each runner gets a clean checkout. The marker has no token permissions and performs no deployment. Do not dispatch Pages or the lobby workflow for this test. Only enable required checks after validating the runners.

E1 is installed locally. From the repository root, git apply --reverse --check games/editor/xtask/E1.patch checks the original installation without modifying the engine. The inspection feature adds Session::inspect_json. The engine plan adds opt-in native tests and a WASM check while preserving default checks.
