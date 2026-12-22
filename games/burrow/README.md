# Burrow

Two players duel in a destructible cave on one keyboard or in a browser room. Spawns vary with each cave. Respawns favor clear tunnel floors away from the opponent and the last death. Dig through dirt, grapple across gaps and use solid rocks for cover. Each player starts with four lives.

Run `cargo run -p burrow` from the workspace. For the browser, run `trunk serve --release --address 127.0.0.1 --port 8138` from this directory and open [Burrow](http://127.0.0.1:8138/).

## Main menu

Click a choice or use Up, Down and Enter. L starts or resumes a local split-screen duel. U opens online rooms in the browser. B opens the Weapon Lab and H shows controls. Escape pauses local play and returns to the main menu. Back from the lab or controls returns to the screen you opened it from.

## Online rooms

Start the browser game as above. In a second terminal in this directory, run `npm ci --prefix relay` once and then `node relay/server.mjs`. For a local test, open two browser windows on the same game URL.

1. Save your five P1 weapons in the lab before joining. Both players use their own P1 controls, including the selected Modern or Classic layout.
2. Press U or click Online. Choose Host Room and share the six-digit code with the other player. Waiting rooms expire after five minutes.
3. The second player enters that code and clicks Join. The host plays Azure and the guest plays Ember. Each browser shows one full-width camera following its player. The scoreboard marks your miner with YOU. Either player can press Enter after a win to start a new cave.
4. Leave returns to the main menu. Choose Resume to continue a paused local match. Keep the game visible during play. A long pause or dropped connection ends the room.

The relay sends both players the same seed, equipped weapons and ordered inputs. Both browsers must run the same build. The relay defaults to loopback. For LAN play, bind Trunk and the relay to the host's LAN IP (Trunk's `--address` and the relay's `HOST` environment variable). HTTP clients use port 8147 on the game host. For internet play, serve the output of `trunk build --release` over HTTPS and reverse proxy WebSocket upgrades at `/duel` to `127.0.0.1:8147/duel`. Use a single relay instance. Room codes are intended for casual games with friends.

## Modern controls

| Action | P1 | P2 |
| --- | --- | --- |
| Move | A / D | Left / Right |
| Aim | W / S | Up / Down |
| Jump | Space | J |
| Fire | F | K |
| Dig | G | L |
| Throw or drop hook | Q | O |
| Reel in / out | Z / X | N / M |
| Cycle weapon | E | I |

Press H for help, C to switch layouts, V for a fresh cave or Enter after a win for a rematch. Reloading starts in Modern.

## Classic controls

These follow the [Liero 1.33 controls](https://oldgamesarchive.org/games/liero). Some systems reserve Alt combinations, so the Modern rope shortcuts work here too.

| Action | P1 | P2 |
| --- | --- | --- |
| Move or swing | D / G | Left / Right |
| Aim | R / F | Up / Down |
| Jump or release | Left Alt | Right Shift |
| Fire | Left Ctrl | Right Ctrl |
| Change | Left Shift | Right Alt |
| Dig | D + G | Left + Right |

Aim at a ceiling and hold Change while tapping Jump to cast. Hold Change and aim up or down to adjust length. Release Change and move sideways to swing. Tap Jump to let go with momentum. Hold Change and tap left or right to cycle weapons.

## Duel regression

From games, run `node xtask.mjs plan burrow` and `node xtask.mjs verify burrow`. The recorded_browser_duel test replays the opening of a local two-browser duel from src/duel-replay.json. It checks matching inputs, movement direction, terrain, player state, shot count and match outcome. The fixture contains no room code. To capture and verify a new duel, follow the browser instructions in ../editor/xtask/README.md. The fixture is test-only and does not ship with the game.

## Weapon Lab

Press B to pause. Pick a player and one of their five slots. Choose one of six Recipes or use Random. Combine Shot patterns and flight paths with Impact triggers and effects. Shards have independent speed, shape, flight, damage, fuse, gravity, bounce, blast and color settings. Click the name to rename a weapon. Undo reverses the last edit. Aim in the range and hold Space to test. Try a moving target or slow motion and compare hit and damage totals. Rebuild resets the range. Try these combinations starting from the stock presets.

- **Fireflies** — Pick Starfall, keep Seeker, set burst to 5, spread to 90 and shards to 3. Watch the fan converge.
- **Tunnel fan** — Pick Drill, keep Borer, set burst to 3, spread to 35 and delay to 450 ms. Aim into dirt.
- **Ceiling popcorn** — Pick Mushroom, keep Wave, set gravity to -100, bounces to 6 and shards to 8. Aim low and watch the shots rise.

Press Enter to save and equip before changing slots or leaving with B. To reset a slot, click Stock and save again. The browser stores presets locally for the current site. The desktop game stores them in `burrow-v1.json` beside the executable.
