# Meridian · Technology and research

Part of the [real-time campaign](MERIDIAN-PLAN.md). Let players start with a problem on the map, compare proposed solutions and see when the first working upgrade could enter service.

## Findings from Aurora 4X C#

### Scientists and laboratories

Aurora's standard research system assigns a scientist and laboratories to a project. Technologies cost research points (RP). Each scientist has a speciality, a research bonus and a cap on the number of labs they can direct. More labs help only up to that cap. The wiki describes a fourfold increase to the scientist's **bonus** in their own field. A listed 25% bonus therefore becomes +100% in-field, giving twice the base output. Scientists develop through active work. A project can retain progress through cancellation, and a scientist can have follow-up work queued. [Research guide](https://aurora4x.net/wiki/index.php/Research)

The C# developer notes describe separate logistics and ground combat fields, a research administration rating that limits lab assignments and a substantial penalty for retraining scientists. This makes the availability of specialists a strategic constraint. [Aurora launch documentation](https://aurora4x.com/t/aurora-v1-0-0-launch-documentation/40)

### What research unlocks

The [nine research fields](https://aurora4x.net/wiki/index.php/Research) cover different parts of the campaign.

| Aurora field | Example decision for Meridian |
| --- | --- |
| Biology and genetics | Support more settlers on a marginal world or invest in habitats |
| Construction and production | Improve mine output, expand yards or increase lab productivity |
| Defensive systems | Trade armour mass against shield power |
| Direct fire weapons | Improve range or sustained fire |
| Ground combat | Equip expeditions and defend outposts |
| Logistics | Extend deployment or speed up freight transfers |
| Missiles | Allocate limited space among propulsion, guidance and payload |
| Power and propulsion | Increase ship speed or reduce fuel demand |
| Sensors and control systems | Improve detection or tracking |

Some advances change a rate directly, such as output per research lab. Others expand the options in a component designer. A discovery can require a particular advance from another line. For example, Aurora's electronic intelligence modules require corresponding electromagnetic sensor technology. [Research rates](https://aurora4x.net/wiki/index.php/Research) and [developer notes on electronic intelligence](https://aurora4x.com/t/aurora-v1-0-0-launch-documentation/40?page=2)

### From theory to hardware

Aurora lets the player preview components using available or upcoming technology. A design using future technology must wait for its prerequisites. A prototype based on known technology can become a research project directly from the class designer. It remains available for planning during research. Unfinished prototype components prevent shipyard tooling. This separates deciding which capability to pursue from committing to a particular piece of equipment. [Developer notes on prototypes](https://aurora4x.com/t/aurora-v1-0-0-launch-documentation/40)

Exploration can contribute too. Ruins can yield technical information, and recovered alien equipment can be disassembled at a research facility for progress. [Research and recovery](https://aurora4x.net/wiki/index.php/Research)

## Meridian proposal

The following values and rules are proposed for Meridian. Start with one research colony and three fields. Add more only when their benefits are visible in play.

### Research in the home system

Offer a finite starting research budget before the campaign begins. The default spacefaring allocation covers the two survey instruments, basic commercial propulsion, automated mines and both qualified drive options in the [drive metal test](MERIDIAN-SYSTEMS.md#materials-and-shortages). In manual setup show the starting ships or industries a change would disable. Keep the planetbound start on a separate budget with attainable prerequisites.

Present projects by discipline and by what they enable. Track known principles, unqualified designs and manufactured inventory separately. A published theory is available throughout the faction. An existing engine in the depot stays at its original revision. The designer can preview one tier beyond current knowledge and list every dependency between the draft and a working ship.

| Component state | Player action | Production consequence |
| --- | --- | --- |
| Future concept | Compare the next technology tier and queue missing research | Forecast only |
| Prototype | Adjust specifications and save an immutable candidate | Class remains a draft |
| In qualification | Assign a lead and labs, suspend or resume | No tooling until the last required part qualifies |
| Qualified | Reuse the revision across classes | Check yard, materials and funding separately |

A scientist leads one active project at a time. Show the lab cap, normal output and field bonus separately. Allocate experience from productive time, including unfinished work. Offer automatic succession by matching speciality and then available capacity. Keep surplus labs free if a replacement has a lower cap. Allow the player to pin a successor or leave the post vacant. Never invent work for idle labs.

Expand the three initial disciplines as systems arrive. In phase 4 add logistics and biosciences for tenders, habitats and colony development. In phase 5 add protection, beam systems, ordnance and surface operations. Survey grows into sensors and control, while propulsion includes generator design. Each discipline must change an observable capability, production rate or design constraint.

### Worked example · Can Relay B meet its reserve policy?

On the [Cinder route](MERIDIAN-SHIPS.md), Relay B has 4,000 units of propellant and travels for 20 days per round trip. The reserve policy requires 800 units on return. The stock engine burns 175 units per travel day, leaving 500. The designer calculates the maximum acceptable daily burn as (4,000 − 800) ÷ 20 = **160 units**.

Use a phase 3 replay of the Cinder scenario. Choose Relay A at setup for a later arrival or dispatch Relay B under an explicit reserve exception. With B in service, start a parallel research programme to improve subsequent trips.

| Stage | Work | Earliest result |
| --- | --- | --- |
| Preview | Compare the existing engine with a proposed equal-mass, equal-speed drive burning 155 units/day | 900 units remaining, 100 above policy |
| Theory | Research efficient injection for 300 RP | Day 10 unlocks a component design option |
| Component | Qualify the exact engine revision for 150 RP | Day 15 permits manufacture |
| Refit | Spend the reserved materials and occupy an available compatible slipway for four days | Day 19 returns the upgraded ship to service |

Day 19 is the earliest possible completion for an idle test hull at Haven with immediate yard access and uninterrupted research. An actual Relay B dispatched on day zero finishes unloading on day 21. Suspend the repeat order and refit it from day 21 to day 25. On departure with full tanks it reaches Cinder on day 35, ahead of the revised day 58 fuel deadline. Cinder starts with only 18 days of fuel. **Research cannot save the first shipment.** The player needs an operational solution today while the labs improve future trips. Show the unlock date and the first usable ship date separately.

### Starting research portfolio

| Field | First project | Effect | Follow-up |
| --- | --- | --- | --- |
| Propulsion | Efficient injection | Unlocks a fuel-saving design setting | Qualify the proposed Relay engine |
| Industry | Ore sorting | Raises Haven's ore processing capacity from 100 to 125 t/day | Improve automated drills |
| Survey | Spectral analysis | Unlocks a survey sensor design | Qualify and fit the sensor to shorten scans |

Give Haven six labs, each producing 5 RP per simulated day. The propulsion lead can direct four labs and gains 50% in-field. Four labs therefore produce 30 RP/day. The other two can research industry or surveying concurrently under another scientist. At two labs the propulsion chain instead takes 30 days. Show the effect on both projects before reallocating staff.

For comparison, ore sorting cuts processing of the [first 800 tonnes](MERIDIAN-SYSTEMS.md) from eight days to 6.4 days if ready when unloading finishes. It does nothing for a refinery waiting on an empty dock. Show the current limiting step in the forecast.

### Research screen

- **Find an outcome.** Select a blocked order or a ship design warning to open relevant projects. Filter by field, missing prerequisite, available scientist or colony.
- **Compare alternatives.** Display the prerequisite chain, project costs, projected dates and before/after mission results. Mark each effect as automatic, new construction or refit required.
- **Assign a team.** Show free labs by colony, scientist speciality, lab cap, effective output and the date a proposed reassignment would delay other work to.
- **Queue a programme.** Queue theory and a specific prototype together. If a dependency is missing, show the blocked item and let another eligible project run. Never silently substitute a different component revision.
- **Put it into service.** On completion link to the affected designs, yards, material stockpiles and eligible refits. Keep existing ships unchanged until their refit finishes.

### Rust simulation rules

1. Define technologies with stable IDs, fields, RP costs, prerequisite IDs and typed effects. Validate missing IDs, cycles and unreachable starting projects on load. Store each faction's progress separately.
2. Keep lab capacity local to a colony. Assign each lab and scientist to at most one active project. Use one lead per project initially. A forecast may include queued labs but cannot spend them twice.
3. Use the campaign clock. Accumulate fractional RP with fixed units and a carried remainder. At a rate change, settle progress at the old rate first, invalidate the old finish event and recompute the date. Pause keeps progress fixed while allowing reassignment.
4. On completion, apply the effect once, refresh affected forecasts and begin the next eligible assignment at that timestamp. Return to the shared event queue before advancing. A frame can finish several projects unless an interrupt stops the clock first.
5. Key component progress to an immutable specification revision. Cosmetic renaming preserves progress. Changing performance creates a new revision. Beyond the first prototype, permit reuse of identical qualified parts across classes.
6. Later, let expeditions return samples or salvage. Deliveries to labs can award partial progress on relevant projects. Consume each sample once and preserve any outstanding prerequisites.

### Acceptance checks

- Finish the propulsion chain at days 10 and 15 at every speed, including after saving mid-project. Verify the idle hull changes on day 19 and the returning hull on day 25.
- Remove two propulsion labs on day 5. The first 150 RP remain. The next 150 take ten days, moving theory completion to day 15 and component completion to day 25.
- Pause a project, reassign its scientist, then resume under a different lead. Retain all earned progress and prevent duplicate lab use.
- Block tooling for a class with two experimental parts until both are qualified. Verify that a sibling class using only finished parts can proceed.
- Complete ore sorting halfway through an 800 t batch. The first 400 t take four days and the remaining 400 t take 3.2 days. Total processing time is 7.2 days.
