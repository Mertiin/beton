# Meridian · Campaign gap review

This review covers the [roadmap](MERIDIAN-PLAN.md), [ships](MERIDIAN-SHIPS.md), [resources](MERIDIAN-SYSTEMS.md) and [research](MERIDIAN-TECH.md). It distinguishes missing rules from features already named in the roadmap. The mechanics below are proposals for the continuous Rust simulation. The references document the Aurora features that prompted them.

## Campaign and tutorial scope

The [main campaign](MERIDIAN-PLAN.md#the-main-campaign) is open-ended. Cinder supplies repeatable numbers for testing. Its day counts assume departure at simulation time zero, no refit and no research upgrades. Use a separate save for the improved engine test. The phase 3 sandbox uses moving bodies and derives dates from actual orbits.

## Before the first playable mission

### 1. Give standing orders a way to fail and recover

Repeat routes exist in the plan. Define what the crew does when a stop becomes impossible. Aurora's [conditional and standing orders](https://aurora4x.com/t/aurora-v2-6-0-patch-notes-september-6th-2025/23?page=2) include returning to work after a refuelling diversion.

- A direct order runs once. A standing order chooses eligible work when idle, such as surveying the nearest unclaimed body within safe return range. A conditional order interrupts work when a named condition changes. Evaluate manual overrides first, then safety conditions, queued work and finally idle assignments. Resolve equal choices by stable target ID.
- A route describes routine work. A condition such as insufficient return fuel can suspend it. Store the interrupted step, destination, loaded cargo and reservation IDs.
- Before departure, check required freight, working propulsion, reachable fuel, reserve policy and destination access. A partial ore load is acceptable. A missing emergency fuel delivery requires an explicit decision.
- When a condition cannot be satisfied, wait at a safe location and issue one actionable warning. Recheck on relevant stock, route or policy changes. Avoid retrying every simulation tick.
- Player overrides take priority. Cancelling an order releases unused reservations and leaves loaded cargo aboard. Resuming must never repeat an already completed transfer.

**Test** — Interrupt a survey for refuelling, save during the diversion, then reload. Resume at the unfinished target. Remove the fuel source and verify a single warning and no endless order loop.

### 2. Make high speed safe

Aurora supports [configurable event interruptions](https://aurora4x.com/t/aurora-v3-0-0-patch-notes-november-1st-2026/49?page=2). Meridian already proposes alert preferences. Define when they take effect.

At one game hour per real second the 18-day fuel window lasts 432 seconds at 1×, 43.2 seconds at 10× and 4.32 seconds at 100×. Relay A's last on-time departure is day 3, just 0.72 real seconds after starting at 100×.

- Warn about the **last safe action**, including loading and transit, before the stock reaches zero. With safety slowing enabled, schedule a warning five real seconds before the last safe departure at the selected speed. If already inside that window, slow immediately. Keep time running and let the player override the cap. A missed deadline switches to recovery guidance.
- Support log only, notify, slow and optional pause per category. Continuous mode overrides pause with slow. Group repeated alerts by cause. Keep routine completions in a searchable timeline. Link each warning to its order, inventory and affected job.
- At an interrupt timestamp finish simultaneous transfers before checking for missed deliveries. Only a configured pause stops the clock. For a slowdown discard the old speed request beyond that instant and continue at the new speed.

**Test** — Request 100× at launch with no delivery scheduled. Show the deadline before accelerating. Depart on day 3 and verify no shutdown warning at day 18. Destroy the delivery ship in a later scenario and reopen the warning.

### Repeat-trip test

The original mission budgeted cargo fuel but omitted depot propellant. The revised scenario reserves 7,000 units at Haven, enough for two top-ups of either starter ship. Assume departure on day zero, immediate fuel transfer, one day of total handling per cycle, and an approved reserve exception for Relay B.

| Starting ship | Fuel deliveries at Cinder | Propellant per top-up | Haven propellant after two top-ups | Fourth departure blocked |
| --- | --- | ---: | ---: | --- |
| Relay A | Days 15, 46, 77 | 3,000 | 1,000 | Day 93 |
| Relay B | Days 10, 31, 52 | 3,500 | 0 | Day 63 |

With no downtime, Cinder consumes its initial 18 t plus 120 t delivered by day 138. On the fourth departure show both missing freight and insufficient propellant. Barely meeting the campaign's first launch target does not prove that the route can run indefinitely.

**Next scenario** — Add a replenishment contract with a delivery date and price. Graduate to local fuel production once volatile extraction is available. Compare producing locally with importing. Test a late contract and partial fulfilment.

## Campaign milestones and remaining decisions

| Phase | Area | Rule to implement | Acceptance test |
| --- | --- | --- | --- |
| 2–3 | Treasury and trade | Start a treasury ledger with contract fees, wages, upkeep and yard commitments. Forecast spending before accepting a project. | The same funds cannot pay for two contracts. Cancelling releases only unspent funds. |
| 3 | Command staff | Start with captains, engineers and governors. Give each a visible effect, a deputy and an optional automatic replacement. | Losing a specialist changes the relevant forecast once. No ship becomes stranded solely because a post is empty. |
| 4 | Population and settlement | Model labour, housing, voluntary migration, unrest and gradual changes to atmospheric conditions. Compare habitats with terraforming and automated extraction. | A shortfall in housing limits arrivals. Losing workers reduces staffed production while automated drills continue. |
| 4 | Civilian shipping | Give independent carriers finite ships, operating costs and routes. Allow freight bids, passenger service and closed ports. Use the same cargo ledger as player vessels. | Two carriers cannot collect one shipment. Closing a port forces a diversion and revises the buyer's ETA. |
| 4–5 | Intelligence history | Store dated observations, confidence and source separately from the true vessel. Infer likely classes from repeated sightings. | After losing contact the player sees an aging estimate. Hidden course changes stay hidden from the AI and player alike. |
| 5 | Diplomacy | First contact begins with uncertain identity and willingness to communicate. Add passage rights, territorial claims, warnings and withdrawal deadlines. | A survey ship can cross a disputed border and withdraw without triggering automatic war. |
| 5 | Planetary control | Start with blockade, evacuation, negotiated surrender and relief convoys. Add troop lift, garrisons, supplies and occupation later. | A blockade cuts imports but leaves local stocks intact. Holding orbit alone never transfers ownership. |
| 5–6 | Rival strategy | Give each faction a current objective, knowledge-limited planning, a budget and fallback orders. Start with one rival competing for a surveyed moon in a shared frontier system. | Deny its preferred route. It chooses a known alternative, negotiates or postpones expansion without revealing hidden deposits. |
| 6 | Optional objectives | Offer open-ended play plus a frontier charter. Require two independently supplied settlements, a reserve target and one year of reliable service. Define recovery through aid or salvage if the final freighter is lost. | Losing a ship creates a recovery decision. A charter victory allows continued play. |

### First contact exercise

Use a frontier system with two jump approaches, one valuable moon and a neutral shipping company. Each faction has a different survey history. A civilian sighting creates an uncertain report. The player can divert traffic, send a picket or request communication. The rival values the moon according to its own shortages. It may decline contact.

If communication succeeds, let the parties negotiate passage, a mining lease or a withdrawal deadline. Store who granted access, the covered locations, permitted activities and expiry time. Before dispatch, warn if permission will expire during the voyage. On expiry, invalidate affected route forecasts. Closing the border while a convoy is under way should produce a decision to wait, divert or risk an incident.

Run the exercise twice. In the first run, negotiate access and deliver the cargo without combat. In the second, lose contact, withdraw the picket and reroute around the disputed moon. Check that unseen rival activity never appears in the player's event log, and that domestic production continues while the diplomatic panel is open.

### Research behind these priorities

- Aurora's [civilian shipping and command rules](https://aurora4x.com/t/aurora-v1-0-0-launch-documentation/40) give shipping companies income and give specialist officers operational responsibilities. [Population and production](https://aurora4x.net/wiki/index.php/Population_and_Production) connects staffing and financial conditions to industrial output.
- Aurora's [communication, intelligence and ground operations notes](https://aurora4x.com/t/aurora-v1-0-0-launch-documentation/40?page=2) distinguish translation, electronic observation and ground supply. These suggest separate stages for detecting a neighbour, understanding intentions and contesting a settlement.

## Implementation order

1. **Phase 0** — Record why each state change occurred. Save interrupted orders, alert acknowledgements and reservations. Replay the same command log at several speeds. Check for duplicate transfers and negative inventory.
2. **Phase 1–2** — Complete the three-trip test and missed-delivery recovery. Add a fleet list filtered to blocked orders and a forecast showing the first affected job. Test the UI at 100×.
3. **Phase 3–4** — Introduce one paid supply contract, then an independent carrier and one settlement competing for workers. Use these to validate costs before adding a full trade economy.
4. **Phase 5–6** — Introduce the frontier rival, then negotiation, blockade and relief. Measure simulation time and alert volume in a seeded campaign at 10, 100 and 1,000 ships before adding detailed ground formations or individual officer careers.
