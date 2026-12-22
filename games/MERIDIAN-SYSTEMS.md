# Meridian · Star systems and resources

Part of the [real-time campaign](MERIDIAN-PLAN.md) and [ship design plan](MERIDIAN-SHIPS.md). The first scenario asks where to mine, how to move the output and whether it will arrive in time. Later campaigns extend those decisions across a network of star systems.

## What Aurora 4X C# does

### Space and exploration

- **A system has an internal geography.** Multiple stars can each have orbiting bodies. A star's mass and luminosity affect its surroundings. Generation zones influence atmospheres, mineral deposits, moons and asteroid belts. Individual bodies have orbital periods and eccentricities. Orbital motion is configurable. [Developer notes on system design](https://aurora4x.com/t/aurora-v1-0-0-launch-documentation/40/37), [system information](https://www.aurora4x.net/wiki/index.php/System_Information) and [game settings](https://www.aurora4x.net/wiki/index.php/New_Game)
- **Exploration has two distinct jobs.** Geological sensors examine bodies for minerals. On some worlds an orbital survey reveals potential for a follow-up ground expedition. Gravitational survey ships investigate locations to discover jump points. A system can be well mapped for mining while its exits remain unknown. [C# survey guide](https://aurora4x.net/wiki/index.php/C-Survey) and [developer notes on ground surveys](https://aurora4x.com/t/aurora-v1-0-0-launch-documentation/40)
- **Interstellar travel follows connections.** Fleets travel to a specific jump point and cross via a compatible drive, a tender or a gate. Jump points form a network. The trip from the arrival point to a colony still takes time. [Jump points](https://aurora4x.net/wiki/index.php/Jump_point)

### Mining and production

Aurora distinguishes the amount of each mineral remaining from how quickly it can be mined. A deposit with accessibility 0.5 yields half the nominal rate. Mines produce each available mineral at its own rate. Automated mines can work without a local workforce. Orbital miners can exploit small bodies, and specialised ships turn gas giant Sorium directly into fuel. [Mining guide](https://www.aurora4x.net/wiki/index.php/Mining)

The eleven minerals make different industries compete for supplies. These are representative uses from the [Aurora mineral reference](https://aurora4x.net/wiki/index.php/Trans_Newtonian_Elements).

| Mineral | Examples of demand |
| --- | --- |
| Duranium | Hull components, armour, infrastructure |
| Neutronium | Factories and shipyards |
| Corbomite | Shields and advanced protection |
| Tritanium | Missile launchers and magazines |
| Boronide | Power plants and refineries |
| Mercassium | Research facilities and infrastructure |
| Vendarite | Ground forces and close defence |
| Sorium | Fuel and jump drives |
| Uridium | Sensors and fire control |
| Corundium | Mines and energy weapons |
| Gallicite | Engines and maintenance supplies |

Mining output enters a local stockpile. Construction draws on industrial capacity, funds and specific materials. Living conditions affect the infrastructure required to support people. A mass driver can send minerals to a receiving installation within the system. Interstellar shipments require cargo ships. [Production](https://aurora4x.net/wiki/index.php/Population_and_Production), [colony cost](https://aurora4x.net/wiki/index.php/Colony_cost) and [mass drivers](https://aurora4x.net/wiki/index.php/Mass_Driver)

## Meridian design

The following rules and numbers are proposals for our Rust simulation. Start small enough that each shortage has a visible cause.

### Home system sandbox

Use a distinct campaign seed for the phase 3 integration test. Start with a moving moon, an asteroid belt, a gas giant, a rocky homeworld and an undiscovered exit. Place the nearest accessible source of drive metal within round-trip range of the starting freighter. Only the test harness knows which body it is.

| Department | What competes for capacity | What the player can change while time runs |
| --- | --- | --- |
| Construction | Mines, habitats, labs, prefabricated parts | Quantity, priority and percentage of staffed factory output |
| Shipyards | Individual builds, repairs and refits | Slipway bookings, yard expansion and tooling |
| Supply | Fuel, engineering spares and ammunition | Stock targets, export floors and emergency reserves |
| Civil economy | Housing, available workers, taxes and imports | Contract prices, destination access and investment |

Use [parallel factory allocations](https://aurora4x.net/wiki/index.php/Construction_Factory) as the reference for industrial control. Give the test colony 100 work units per day after staffing. A 60% allocation to a 300-unit mine finishes in five days. A 40% allocation to a 400-unit lab finishes in ten. If auto-allocation is enabled, the lab inherits the mine's share on day five and finishes on day seven. Recompute at the exact completion time. Missing materials block only affected work. Show unused capacity and its cause.

### Materials and shortages

Use distinct material stocks for structural alloy, dense metal, drive metal, circuitry, reactor ceramics, volatiles, optics, shielding, ordnance casings, habitat polymers and tooling crystals. Recipes make several industries compete for each. Drive metal goes into engines and spares, tooling crystals into mines and precision equipment, circuitry into labs and survey heads. Keep fuel, ammunition, spares and completed components as separate inventories. A prefabricated engine satisfies one matching build requirement and removes its raw inputs and fabrication work from the quote exactly once.

For the phase 3 test, reserve 20 t of the homeworld's 100 t of drive metal for maintenance. The preferred freighter needs 120 t, leaving a 40 t deficit. A compatible lower-power class needs 75 t. Compare these paths before committing the yard.

- **Import** — Survey the moon, deliver an automated mine from starting stores and collect 40 t. At 10 t/day nominal output and 0.5 accessibility, extraction alone takes eight days. Add actual travel and handling. The full-power class leaves the maintenance reserve intact.
- **Redesign** — Choose the qualified slower engine. The yard can start now with 5 t of unreserved metal left. The longer journey may require another supply stop. Compare the first cargo arrival dates as well as launch dates.

For each accessible mineral, multiply rated production by active mines, accessibility and elapsed time. Cap output at the remaining deposit and free storage. Track each mineral separately. Workers constrain staffed mines. Automated mines require delivered machinery. Gas giant harvesters fill ship tanks and need a tanker or a port to distribute fuel. In-system launchers put dated mineral packets in transit between paired sites. Crossing a jump link requires a vessel.

### Survey orders

Geological work accumulates on a body. Gravitational work accumulates at a search location. Progress depends on functioning instruments and time on station. A completed geological scan can reveal a ground-survey opportunity. A completed gravity search can reveal an exit or clear an empty region. Keep partial progress through interruptions. Reserve targets to prevent duplicate assignments unless the player orders cooperation. An exit reveals the local endpoint first. Crossing it establishes knowledge of the far endpoint.

### Cinder tutorial system

| Location | What the player knows at launch | Decision |
| --- | --- | --- |
| Haven, homeworld | Refinery, shipyard, fuel depot and a ship waiting for alloy | Which hull to finish and which shipment to prioritise |
| Cinder, established camp | Accessible ore, limited fuel and an existing stockpile | Keep supplying the camp or relocate equipment |
| Lumen, nearby moon | Known orbit, unknown geology | Spend survey time evaluating a shorter freight route |
| Outer gas giant | Possible future propellant source | In phase 4, deploy a harvester and a tanker |
| Unresolved gravity anomalies | No known destination | In phase 4, investigate with a gravity survey ship |

Keep the generated world and each faction's knowledge separate. A survey reveals a deposit that already exists. Save progress per faction, body and survey type. Display unknown values as unknown. The AI and route planner must obey the same visibility rules as the player.

### Tutorial supply chain

Use the [Relay ships](MERIDIAN-SHIPS.md) with the same travel times and capacities. Camp fuel is freight measured in tonnes. The ship's own propulsion reserve stays in its tanks and is tracked separately.

| Item | Starting value or rule |
| --- | --- |
| Cinder fuel | 18 t on site, consumption of 1 t per operating day |
| First shipment | 40 t of camp fuel already loaded. Haven has another 80 t for two repeat trips. |
| Haven propellant | 7,000 units reserved for the starter freighter, separate from the initial full tank. Top up before each repeat trip during handling. |
| Cinder ore | 600 t above ground, 12,000 t remaining underground |
| Cinder production | 5 drills × 10 t/day × 0.8 accessibility = 40 t/day |
| Lumen after survey | 24,000 t at 0.3 accessibility, 5 travel days from Haven by Relay A. Deploying the same five drills yields 15 t/day. |
| Haven refinery | Processes up to 100 t ore/day. Each 2 t of ore yields 1 t of alloy and 1 t of tailings. |
| Yard requirement | 400 t additional alloy. Other inputs are reserved. Final assembly takes 2 days. |

Relay A arrives on day 15 with three days of fuel remaining at Cinder. Transfer fuel immediately. Load 1,200 t of ore and spend 12 hours loading at Cinder and 12 hours unloading and servicing at Haven. Ore is available at Haven on day 31. After eight days, the refinery has delivered 400 t of alloy. The ship launches on day 41.

Relay B arrives on day 10. Cinder has 1,000 t ready, but the hold fits 800 t. The ship returns and completes handling on day 21. The same yard launches on day 31. Compare the earlier launch against Relay A's larger reserve and higher sustained throughput. The route preview should flag Relay B if the optional 20% propulsion reserve policy is enabled.

Lumen's larger deposit lasts longer, but five drills there cannot keep either freighter full. A third option is to keep Cinder operational and use the new hull to deliver extra drills to Lumen. Show extraction, available cargo and transport capacity together so a short route never implies a full hold.

The starter scenario demonstrates a finite supply run. See the [repeat-trip test](MERIDIAN-GAPS.md#repeat-trip-test) for departure checks, the fourth shipment and the transition to sustained production.

### Growing the economy

1. **Phase 0–2** — Track ore, alloy, camp fuel and ship propellant. Allow partial cargo loads, site-specific reserves and repeat orders. Show tailings in the conservation ledger. Every transfer has a source, destination, amount and arrival time.
2. **Phase 3** — Introduce separate inputs for engines, electronics and energy storage as those components become editable. Attach material recipes to component revisions. The ship designer can then quote a build cost and identify which local shortages delay launch.
3. **Phase 4** — Add volatile extraction, fuel refining, inhabited settlements, automated mines, freight contracts and paired mineral launchers. Let population support depend on atmosphere, temperature, gravity and available habitats. Keep industrial workers, factory capacity, money and physical materials distinct.
4. **Phase 5** — Make route security matter. If a convoy disappears, remove its projected delivery, recalculate the first affected job and suggest the nearest known replacement source.

### System generation and routing

The [research plan](MERIDIAN-TECH.md) defines how local labs, industrial upgrades and geological survey equipment affect this economy. Knowledge is shared within a faction. Building the equipment still requires materials at the production site.

Generate a connected graph from a campaign seed. Store each link as two jump endpoints with local coordinates. Generate bodies from per-system seeds and stable IDs so visiting a system in a different order does not change it. Validate the starting region for reachable construction materials, a viable fuel supply and an accessible path to expansion.

In the Cinder tutorial keep positions fixed for reproducible arrival times. From phase 3 in the sandbox, calculate each body's position from its parent, orbit and simulation timestamp. Predict an intercept for the moving destination. Include flight to each jump point, tender availability, transfer time and the final leg when comparing routes. A route with fewer jumps can take longer. Block an impossible crossing and identify the ship that lacks passage.

### Continuous simulation and interface

The Rust simulation advances production to the next event using fixed units and fractional remainders. Stop at depletion, an empty fuel tank, a full store, a completed job or a delivery. Apply elapsed work before transfers at the same timestamp, then restart eligible jobs. Pause freezes this clock. Render orbital positions on demand in Beton.

The system map should toggle deposits, surveyed bodies, shipping lanes and jump access. The economy view should show local stock, reserved stock, cargo in transit, net daily change, next arrival and time to shortage. Selecting a blocked hull should open its missing alloy, then the refinery's ore forecast, then the freighter's order queue.

### Tests before adding more resources

- Reproduce day 41 and day 31 launches across all speeds and a mid-flight save.
- Delay Relay A five days. Cinder stops on day 18, resumes on day 20 and loses 80 t of output compared with uninterrupted mining. A delivery exactly on day 18 loses nothing.
- Exhaust a deposit partway through a simulation interval. Never extract more than remains or consume fuel after shutdown.
- Reserve the same shipment for two jobs. The second must show a shortage. Cargo in transit is unavailable at both endpoints.
- Survey Lumen with one faction. Another faction must still see unknown geology. Generate neighbouring systems in opposite orders and compare results.
- Remove a jump tender before departure. The convoy must wait or replan, and every dependent delivery forecast must update.
