# Meridian ship systems

Design note for the [real-time campaign plan](MERIDIAN-PLAN.md). The central question in the ship designer should be **Can this ship do the job I have in mind, with the yards and support I have today?**

## What Aurora 4X C# does

The observations below cover Aurora 4X C#, including mechanics shared with the older VB6 edition. The numbers in the Meridian example are original tuning values.

### From research to a commissioned ship

1. **Try equipment before paying for research.** Aurora lets you create provisional components, including designs using the next technology tier. You can compare classes that use these parts. A yard cannot tool up for a class containing prototypes. This gives research a concrete goal. [C# launch notes, Prototype Components and Future Tech](https://aurora4x.com/t/aurora-v1-0-0-launch-documentation/40)
2. **Assemble a class by quantity.** Pick components, armour thickness and intended deployment length. Hull space is measured in units of 50 tons. A longer deployment increases the space needed for the crew. The class screen reports exact size, build and cargo handling times. Locking freezes the design. A descriptive name such as scout is separate from the equipment that determines what it can do. [Class design](https://aurora4x.net/wiki/index.php/C-Class_Design) and [crew quarters](https://www.aurora4x.net/wiki/index.php/Crew_Quarters)
3. **Choose an engine for the mission.** Aurora calculates maximum speed in km/s as 1,000 times total engine power divided by hull spaces. A 100-space ship with 300 power makes 3,000 km/s. Adding 20 spaces of equipment drops it to 2,500 km/s. Engine size, power settings and technology affect fuel economy. Running slower can reduce heat and make detection harder. [Engine design](https://www.aurora4x.net/wiki/index.php/Engine)
4. **Watch the operational classification.** Commercial eligibility depends on the fitted equipment and design constraints. For example, the wiki describes commercial engines as at least 25 spaces at half power or less. Adding a ship-killing weapon can push a transport into military service, changing yard eligibility and maintenance needs. [Commercial vessels](https://aurora4x.net/wiki/index.php/Commercial_vessels)
5. **Find a yard.** Capacity limits the size of each hull. Slipways limit concurrent jobs. Tooling determines which classes the yard can build, and sufficiently similar variants may share tooling. A second slipway helps build two freighters in parallel. Increasing capacity helps build a larger one. [Shipyards](https://www.aurora4x.net/wiki/index.php/Shipyard)

### What matters once the ship launches

| System | Aurora behaviour | Decision it creates |
| --- | --- | --- |
| Fleet movement | A fleet travels together at the speed of its slowest member. Jump drives have size and squadron restrictions. [Fleets](https://aurora4x.net/wiki/index.php/Fleet) and [jump drives](https://www.aurora4x.net/wiki/index.php/Jump_Drive) | Detach a slow transport, wait for an escort or bring a jump tender. |
| Support ships | Tankers, supply ships and ammunition ships can act as sources for other vessels. One design can serve several roles. [Ship roles](https://www.aurora4x.net/wiki/index.php/Ship) | Decide what the support ship may transfer and how much it must reserve to get home. |
| Endurance | Fuel, crew deployment and mechanical upkeep impose different limits. Military ships use maintenance supplies to cover failures. An overhaul reduces accumulated maintenance age. [Maintenance](https://www.aurora4x.net/wiki/index.php/Ship_Maintenance) and [deployment](https://aurora4x.net/wiki/index.php/C-Class_Design) | A full tank can still leave a ship overdue for relief or short of spares. |
| Fire control | A shared active contact can support several shooters. Each shooter still needs appropriate fire control and weapons in range. Beam accuracy depends on the weaker tracking capability of mount and controller. [Combat](https://aurora4x.net/wiki/index.php/Combat_Overview) and [beam fire control](https://aurora4x.net/wiki/index.php/Beam_Fire_Control) | A picket can provide detection for a fleet. Improving a turret alone may leave accuracy unchanged. |
| Damage | Armour can be locally depleted. Penetration can damage individual systems. Some hits can also cause internal shock damage. [C# damage and armour notes](https://aurora4x.com/t/aurora-v1-0-0-launch-documentation/40) | Disabling engines, sensors or magazines changes what a surviving ship can accomplish. |

## Meridian's first ship decision

Keep the starter mission's 15-day delivery as the baseline. Show the player the following comparison in the yard. Assume a fixed route of 1,296,000,000 km each way, full tanks, no queues and one day total for loading and unloading per cycle. The first outbound load is already aboard. The deadline measures arrival with immediate fuel transfer. Propellant is separate from the camp fuel carried as cargo.

| Metric | Relay A, hauler | Relay B, express |
| --- | ---: | ---: |
| Rated displacement | 5,000 t | 5,000 t |
| Cargo per trip | 1,200 t | 800 t |
| Speed | 1,000 km/s | 1,500 km/s |
| Arrival | Day 15 | Day 10 |
| Margin before day 18 shutdown | 3 days | 8 days |
| Round trip including handling | 31 days | 21 days |
| Average inbound ore if full | 38.71 t/day | 38.10 t/day |
| Propellant capacity | 4,000 units | 4,000 units |
| Propellant used per travel day | 100 | 175 |
| Remaining on return | 1,000 units | 500 units |

The express trades cargo space for engines. It saves the camp if departure slips four days. The slower ship carries slightly more ore per day and finishes with twice the fuel reserve. With a policy requiring 20% reserve, only Relay A passes. The inspector should tell the player that Relay B needs **300 more units** to meet the existing 800-unit reserve target. An escort limited to 1,000 km/s removes the express's time advantage. Recalculate consumption at convoy speed.

## How to build it

Implement ship calculations in Meridian's Rust simulation library. The Beton client reads the results for the ship designer, fleet inspector and route previews. Run the same calculations in headless tests.

### 1. Keep designs, ships and fleets separate

| Record | Owns |
| --- | --- |
| Component specification | Stable revision, research state, mass, build inputs, crew, capabilities, installed performance and service requirements |
| Class revision | Component counts, armour, deployment target, support roles, derived capacities, commercial eligibility and reasons, tooling family |
| Vessel | Class revision ID, name, actual crew, fuel, cargo, spares, ammunition, service age, damaged components and repairs |
| Fleet | Vessel IDs, position, course, ordered speed, queued tasks, reserve rules and response to contact |
| Yard | Location, type, maximum displacement, compatible tooling, slipways, material reservations and active work |

Generate both starter presets through the same calculation path that the editor will use. A design revision becomes immutable when commissioned. Editing it creates a candidate successor. Only a completed refit changes the installed revision of an existing vessel. Preserve damage and inventories where compatible, and require unloading anything that no longer fits.

Use the [Relay B research example](MERIDIAN-TECH.md) to test whether a proposed engine clears the return reserve requirement. Track research eligibility per faction and component revision so a captured blueprint cannot change another faction's manufacturing rights.

### 2. Make the designer a mission planner

- **Left pane** lists components, quantities, research state and build cost. Start with engines, tanks, cargo bays, cargo handling equipment, crew spaces, engineering, survey packages and armour.
- **Centre pane** shows installed systems grouped by purpose, a mass breakdown and the changes since the previous revision. Automatically calculate required quarters from crew and deployment. Use a count-based layout for the first editor.
- **Right pane** compares the draft with a commissioned class on a selected route. Show arrival, reserve, sustainable throughput, shipyard readiness and projected cost. Let players add an escort or close a refuelling stop to test the plan.
- **Bottom pane** separates blocking errors from warnings. Each points to its cause and offers an action. A prototype can open its research project. An oversized hull can show suitable yards. A range warning can highlight the first unreachable leg.

### 3. Simulate continuous operation

Use rated displacement for initial speed calculations, independent of how full the hold is. Derive available propulsion from working engines. The slowest operational ship limits fleet speed. Compute propellant burn separately for every member at the actual speed. Use the same functions in route previews, AI planning and live travel.

Schedule arrival, fuel exhaustion, transfer completion, repair completion and crew relief as dated events. Before processing a change, advance affected ships to that instant. An engine loss, tanker rendezvous or order edit invalidates pending forecasts. Replan from the current position. Never reset elapsed travel or round work to a day boundary.

Show **what runs out first**. List propulsion fuel, supplies, ammunition and crew relief separately. A tanker transfer changes fuel. A supply transfer adds spares. A repair restores a component. An overhaul reduces service age. None of these actions silently resets all four limits.

### 4. Command fleets and detachments

Model a fleet as one moving group with a queue. Organise it into named elements such as Screen, Survey and Train. A [detached element](https://aurora4x.com/t/two-questions-from-a-newbie/709) becomes independently commandable. Its vessels keep their position, stores, damage and orders explicitly assigned to that element. Recalculate both groups' speed, jump eligibility and endurance. Rejoining requires a real rendezvous with the moving parent. Never duplicate a cargo reservation during a split.

Distinguish a role label from equipment and yard eligibility. A tanker needs transferable fuel and a working transfer system. A collier carries compatible ammunition. A tender must have spare jump capacity for each dependent hull. Let the player set a protected reserve and a transfer priority. Estimate completion using the slower transfer endpoint. Pause transfers when ships separate and account for the exact amount already moved.

**Exercise** — Detach the slowest tanker, accelerate the escorts and direct the tanker to a depot. Change the escorted convoy's destination during the diversion. The returning tanker must intercept its new position. Warn if the escorts now lack fuel to reach the rendezvous.

### 5. Fleet engagements on the campaign map

Track passive heat and emissions separately from active sensor tracks. Distinguish a suspected contact, a firing solution and a weapon that is ready to fire. Group weapons under controllers. Expose range, tracking, reload, available power and ammunition as separate reasons a shot cannot happen. Let escorts automate defensive fire while the player manages the convoy.

Resolve hits against shields, local armour and installed components. On an engine hit, immediately revise the convoy ETA and warn if the camp will shut down. Offer the player three responses in that alert — split the convoy, dispatch a tug or stay together for protection. This ties tactical damage to the economy.

Give the player three standing engagement policies — observe only, defend assigned ships or engage confirmed hostiles. Set active emissions, preferred range, ammunition reserve and withdrawal threshold per fleet. A hostile track entering range triggers an immediate evaluation. Detection loss, weapon readiness, damage and a new player order each trigger reevaluation. No side waits for another side to act.

- **Search and tracking** — A passive bearing may justify investigating. Sharing a confirmed track lets a second ship attempt a lock. Reject a shot if the controller cannot track the contact. Show which link failed.
- **Defence** — Assign escorts to protect a specific group. Schedule interception, reload and arrival as separate events. A magazine holds finite rounds by design revision. A carrier can recover, refuel and rearm a flight only when it has capacity and stores.
- **Simultaneous hits** — Collect impacts due at the same instant before removing destroyed ships. Resolve each target's local damage in stable event order. A launched projectile remains in flight after its launcher is lost. Recalculate power, propulsion and sensor coverage immediately.
- **Recovery** — Prioritise emergency repairs, move spare parts from a supply ship, tow a disabled vessel or evacuate the crew. Record wreck position and remaining salvage for later investigation.

## Delivery order and acceptance checks

1. **Campaign phases 0–1** — Calculate preset ship stats, create two vessels of one class, damage only one, save and reload. Confirm the healthy ship and blueprint are unchanged. Reproduce the 15-day trip at every simulation speed.
2. **Phase 2** — Show the comparison above using live calculations. Delay departure four days. Relay A arrives on day 19 and Relay B on day 14. Reject transfers that consume a tanker's protected return fuel. Verify long-run throughput over repeated trips.
3. **Phase 3** — Enable component editing, prototypes, tooling, parallel construction, refits and maintenance. Adding an unavailable part must preserve the draft while blocking construction. Launching a revision must leave existing ships intact.
4. **Phases 4–5** — Test a convoy that cannot jump together, a lost sensor contact, a damaged engine and a resupply interruption. Run each at normal and accelerated speed. Final positions, inventories, damage and event order must agree.
