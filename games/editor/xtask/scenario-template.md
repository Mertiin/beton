# Game scenario

Copy this section into the game design or README before implementation.

- Record the approved behavior, platforms, entry point and expected visible result.
- Give a fixed seed, ordered inputs, frame count and observable end state. Add a Rust test that runs twice and compares the state.
- Specify a control, its initial state, the action and the expected state after the action. Add an assertion in browser-check.mjs using the accessible role and name when available. For canvas-only UI, pair a visual check with an explicit simulation assertion.
- Build the local site and check the canvas, input response, console and screenshot. A nonblank canvas alone is a smoke check.
- For multiplayer, isolate two clients, restrict traffic to loopback, compare their seed and inputs, test disconnects and record the soak duration.
- Record plan, verification, skipped checks and evidence paths. Have an independent reviewer compare the result with the approved criteria and flag removed assertions or changed expectations.
