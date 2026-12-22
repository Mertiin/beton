# Meridian

Working title for an original single-player space 4X game inspired by Aurora 4X C#. The player runs an interstellar civilization through ship engineering, exploration, industry and fleet command. **Time runs continuously.** Every faction acts on the same clock, including while the player has a design or production window open.

## The main campaign

Start with a homeworld and an empire to run. The player chooses where to expand, what to build and how much command to delegate. No supply deadline, forced research path or compulsory victory condition. The [Aurora campaign settings](https://www.aurora4x.net/wiki/index.php/New_Game) inform the choices below. The campaign rules and starting values are Meridian's own.

| Start | Initial situation | First strategic choice |
| --- | --- | --- |
| Spacefaring · default | One populated world, local reserves, six labs, a commercial yard, a naval yard, a freighter and two specialised survey vessels | Open an interstellar route, secure domestic fuel or invest in industry |
| Planetbound | A developed planet, limited orbital industry and no starting fleet | Allocate research and factory capacity to reach orbit while keeping the economy solvent |
| Cinder tutorial | Fixed positions, a survey ship and one selected Relay variant | Supply a mining camp before it shuts down |

Let the player set a seed, system count, mineral abundance, rival presence, starting survey knowledge and research budget. Offer a ready-to-play allocation and a manual one. Validate that the selected start has a path to propulsion, surveys and fuel. Put advanced setup behind a separate panel.

### A first session in the spacefaring start

1. Open the homeworld ledger. Compare years of engine material remaining with the time to build new mines. Allocate factory capacity between mines and labs.
2. While the factories run, send one ship to survey nearby bodies and the other to search for jump points. Assign an engineer to compare two drive specifications and a scientist to research the preferred one.
3. When the first geological report arrives, compare a nearby low-yield moon with a distant rich asteroid. Quote the cost of shipping automated mines, then give a freighter a standing order to collect output above the local reserve.
4. A new jump point opens another option. Check whether a tender can take the survey group through, what it costs to bring them back and whether the homeworld can spare the fuel. Staying in the home system remains viable.
5. The map, treasury, class designer and event log reflect these decisions immediately. Continue the same save into civilian expansion, contact and conflict. The optional frontier charter records achievements without ending play.

### First integrated campaign test

Run phase 3 with a single home system, six labs, both surveys, a local mineral shortage and parallel factory queues. A player can relieve the shortage through mining or a change to the planned ship class. Test both solutions from the same seed. A discovered exit can be recorded before phase 4 enables travel. The Cinder scenario remains a separate regression test.

## Optional tutorial · Cinder

Your home shipyard is 400 tonnes of alloy short of its next hull. A survey ship is approaching an uncharted moon. A loaded freighter waits at home, and a remote mining camp has 18 days of fuel left. Can you keep the mine running and deliver enough ore to finish the next ship?

1. Select the camp's fuel warning to see its burn rate, reserves and projected shutdown time.
2. Send the first fuel shipment, unload, collect ore and return. Preview arrival time, cargo space and fuel left after the return trip before committing. Include loading fuel at home in the repeating order.
3. While the freighter is moving, send the survey ship to scan the moon. A rich deposit gives you a choice between expanding the old camp and starting a shorter supply route.
4. Change the freighter's orders in flight. Its revised route starts at its current position. If the camp runs dry, mining stops and resumes when fuel arrives.
5. Deliver ore, refine alloy and launch a second freighter. Turn the supply run into a repeating route and see how many days of reserves it maintains.

Select Relay A or B before the tutorial clock starts. Only that freighter and the survey ship start in service. The yard has a separate partially built freighter. The tutorial succeeds after delivery and launch, even if the player had to recover from a shutdown. The same rules handle both presets.

## Resources and star systems

The [systems and economy plan](MERIDIAN-SYSTEMS.md) defines the starting stocks, extraction rates, transport rules and survey discoveries. Keep fixed positions for the tutorial. The campaign uses moving destinations from phase 3 and interstellar routes from phase 4. The player can trace a blocked shipyard job back to the missing delivery, mine or unsurveyed source.

## Ship design and operations

See the [ship systems plan](MERIDIAN-SHIPS.md) for the Aurora 4X C# research, worked freighter comparison, simulation rules and test cases. Give the first two ships component-based designs from phase 0. In phase 2 let players compare two preset variants against the actual supply route before commissioning the second hull. Phase 3 opens the full editor for those same designs.

## Technology and research

The [research plan](MERIDIAN-TECH.md) connects scientists and labs to ship design, exploration and local industry. In phase 3, preview a more efficient engine on the Cinder route, research it and refit one freighter. Keep the original phase 2 mission playable with starting equipment.

## Real-time rules

- Start running when the player enters the map. Show explicit speeds of 1 second, 1 minute, 6 minutes, 1 hour, 10 hours, 100 hours or 10 days of game time per real second. Default to 1 hour/s. The tutorial examples call this 1×. Tactical speed is 1 second/s. All speeds advance the same clock across every system.
- Space toggles pause. Accept orders at any speed, including pause. A paused order changes the queue and forecast immediately. Physical work starts on resume. No end-turn command, mandatory event acknowledgement, combat round, daily production batch or synchronised AI planning phase.
- Opening a window never pauses time. Keep unsaved drafts separate from live orders. Recheck inventory, dates and availability when the player commits. If the quote changed, show the difference and preserve the draft.
- Track elapsed simulation time as integer seconds. Use a monotonic wall clock to request advancement. Rendering reads snapshots and interpolates movement independently. Changing speed only changes how fast simulated time passes.
- Advance to the earliest of a scheduled event, an incoming order or the requested time. Integrate fuel, production and movement over that interval. Schedule thresholds such as fuel exhaustion explicitly. Invalidate outdated arrivals when a ship changes course.
- Resolve simultaneous events in stable order. Account for elapsed consumption and production first, then arrivals and transfers, then reevaluate jobs and alerts. A delivery at the shutdown instant causes no lost production.
- Cap simulation work per frame. Reduce achieved acceleration when overloaded and show the actual speed. Never skip events. Clear unprocessed wall-clock backlog on pause so the player can intervene immediately.
- Default to slowing on hostile contact and warning on shortages. Auto-pause is opt-in per alert type. Offer a continuous mode in which alerts can only notify or slow. Always show the actual speed and the reason for a slowdown. When the danger passes, offer to restore the prior speed.

### Real-time acceptance test

During a 60-second engagement at tactical speed, a freighter reaches port at second 12, a research project finishes at second 30 and an escort loses an engine at second 45. A factory in a different system earns exactly 60 seconds of work. Re-run with automatic slowing disabled at maximum acceleration. Compare the same simulated instant, including the updated fleet course. With optional pause on damage, stop at second 45, discard unused wall time and continue from that timestamp. AI decisions use dated triggers and each faction's observations.

## Command screen

```text
 MERIDIAN    System / Colonies / Fleets / Design / Research    Date   Speed   Pause
 ┌─────────────────┬──────────────────────────────────┬──────────────────────────┐
 │ Search          │                                  │ Selected freighter       │
 │ Home system     │       Zoomable orbital chart     │ Fuel and cargo           │
 │   Colonies      │                                  │ Destination and ETA      │
 │   Shipyards     │       Planned course             │ Return reserve           │
 │   Fleets        │       Arrival markers            │ Queued orders            │
 │   Survey sites  │       Supply routes              │ Edit / Repeat / Cancel   │
 ├─────────────────┴──────────────────────────────────┴──────────────────────────┤
 │ Timeline   Camp fuel runs out in 18d     Delivery in 15d     Margin +3d       │
 └───────────────────────────────────────────────────────────────────────────────┘
```

Keep the clock and alert strip visible across screens. Use a dark chart with thin orbital tracks, readable labels and symbols for status. Let players filter and sort dense tables, pin comparisons, and jump from any warning to the affected ship or colony. Explain blocked jobs with a missing quantity and the next possible delivery. Route previews and execution share the same calculations.

### Connected command views

| View | Live decisions |
| --- | --- |
| Galaxy and system charts | Switch between jump connections and orbit-scale geometry. Filter by fuel reach, survey status, contact age or travel time. |
| Population and industry | Select a colony, assign production shares, check workers, reserves, civil demand and outbound freight. |
| Naval organisation | Expand a fleet into detachments and individual vessels. Edit orders, formation, replenishment rules and engagement policy. |
| Design, research and yards | Keep a class draft pinned while comparing scientists, component options, available slipways and the first delivery date. |
| Intelligence and diplomacy | Trace a claim or sighting to its source, inspect confidence and give a fleet instructions for uncertain encounters. |

Preserve selected objects, filters and scroll position across views. Double-clicking an alert centres the relevant object. Returning restores the previous context. Live tables retain row selection by ID when values change.

## Implementation sequence

The [campaign gap review](MERIDIAN-GAPS.md) lists missing decisions and acceptance tests by phase. Prioritise safe time acceleration, recoverable orders and repeat-trip logistics before expanding the technology catalogue.

| Phase | Deliverable | Acceptance check |
| --- | --- | --- |
| 0. Clock and orders | Headless seeded scenario, simulation clock, event queue, command log, save/load | Replay identical orders to the same date at every speed and after a reload. Compare state, inventories and pending events. |
| 1. Flight | One system, fixed body positions, two ships, map, selection, fuel, travel and rerouting | Redirect mid-flight. The old arrival never fires. Pause freezes ships while allowing edits. |
| 2. Supply mission | Survey, deposits, cargo transfers, refining, shipyard, alerts and repeated routes | Complete the mission above. Test shortages, full holds, no fuel, duplicate reservations and interrupted orders. |
| 3. Home system sandbox | Moving bodies, both surveys, factory shares, treasury, component research, class design, yard tooling and refits | Solve the first shortage two ways. A refit changes only the selected ship. |
| 4. Expansion | Seeded systems, jump transit, planetbound start, colony founding, civilian carriers and automated logistics | Supply a distant colony across two systems. A broken route identifies the exact missing link. |
| 5. Contact | Sensor tracks with uncertainty, AI logistics, diplomacy, interception, damage and repair | An opponent scouts and disrupts a route using only its own observations. Combat and civilian traffic continue together. |
| 6. Campaign | Rival economies, treaties, strategic objectives, long-run balancing and performance | Run a multi-faction campaign unattended, then resume from a save and inspect bottlenecks. |

## Technical direction

Build Meridian in Rust using the existing Beton engine. Create `games/meridian` as a standard Cargo workspace member. Put the simulation in the package's Rust library and the Beton client in its binary. The client handles rendering and input, sends commands and reads simulation snapshots.

Keep the simulation independent of the UI. Commands carry stable IDs, simulation timestamps and sequence numbers. Save the scenario seed, random generator state, clock, active orders, resources, pending events and schema version. Store quantities in fixed units and carry fractional production forward. Use double precision for system-local positions in kilometres, converting to screen coordinates relative to the camera.

## First engineering task

Build a headless freighter test with a 15-day delivery and 18 days of reserves. Verify a three-day margin, reroute it to arrive on day 20 and verify two days of downtime. Repeat with a day-18 arrival, a pause and a mid-flight save. Only then connect the chart and order inspector. Defer multiplayer, 3D rendering and detailed planetary combat until the supply mission is fun.
