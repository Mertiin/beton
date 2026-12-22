# Meridian · Cinder Run

A playable real-time logistics scenario built in Rust and Beton. Run `cargo run -p meridian` from the workspace. For the browser, run `trunk serve --release --address 127.0.0.1 --port 8139` from this directory and open [Meridian](http://127.0.0.1:8139/).

## First flight

Drag the tactical chart to pan. Use **Zoom +**, **Zoom −** and **Recenter** in the toolbar. Toggle names, orbit lines and other overlays in **System display**. Select a marker or a row in **System bodies** to inspect it. The table lists the primary star, planets and moon. The asteroid belt is selectable on the map only. These fixed chart positions are illustrative. Use S for Lumen. Player-built groups survey Vesper and Ilex through Fleet.

The scenario starts paused with Relay A at Haven. Use **New** to choose Relay B for a faster journey with less cargo and a smaller return reserve.

1. Press **S** to order a six-day geological scan of Lumen. Select Lumen to read the report once complete.
2. Press **R** to enable automatic repeat trips. Press **F** to dispatch the loaded freighter. Dispatch at day zero starts the clock. Space pauses or resumes.
3. Use **+** and **−** to adjust time. The display shows simulated time per second. Near the last safe departure, the docked ship's safety warning limits acceleration until departure or the deadline passes.
4. Click Cinder to monitor mining. The camp runs out on day 18 without a delivery. A late shipment restarts the mine. **F** during outbound travel recalls the ship with its cargo and cancels repeat orders.
5. Check Haven for ore, alloy and depot stocks. After 400 tonnes of alloy, final assembly takes two days. The launch completes the objective. You can continue watching the finite three-delivery supply chain.

**Save** stores one local run in browser storage or beside the native executable. **Load** restores the orders and date paused. New games leave the save slot alone until the next save.

## Industry, research and shipbuilding

Open **Industry** to build facilities at Haven. The colony starts with 240 t of free alloy and 100 t of drive metal. The initial yard project takes the first 400 t of newly refined alloy. Later production joins the free stock. Construction reserves materials immediately. Cancel a build to release them and lose the work done. Priority is a relative weight, with zero suspending work. When a job finishes its share goes to the remaining active projects.

Try a fuel plant, a metal mine and a lab together. A fuel plant keeps the Cinder route supplied beyond the initial three trips. In **Research**, use the plus buttons to split six labs between ore sorting and assembly lines. Change assignments at any time without losing progress.

Once the moon survey and the first hull are complete, choose **Shipyard** → **Standard** and **Open Lumen route**. The first freighter now serves the moon. Each additional shuttle takes 12 days to build and joins on the following departure. Each ship returns up to 165 t every 11 days until the 24,000 t deposit is exhausted. This service abstracts local mining and fuel. Haven metal mines and fuel plants currently have unlimited feedstock.

## Create a standalone part or weapon

Open **Parts** in the top toolbar. Select **Beam weapon** and use the arrows to choose a laser, railgun, particle beam or plasma cannon. Change calibre, energy, focus and capacitor to see mass, material cost, output, reach, power draw and firing interval. Click the name field, type up to 12 letters or digits and press Enter. **Create prototype** puts the design in **My designs** without needing a ship.

Use the catalog arrows to select a saved part. Research it with idle labs or fit it to the current ship draft immediately. **Fit with support systems** adds supporting equipment to the draft. Check power and launcher compatibility before registering the class. Production requires completed research. **Edit a copy** creates a new revision without changing previous ships. The main **Save** button persists the catalog with your campaign.

## Build a ship and fly it

1. Open **Designer**. Use the arrows above the summary to choose Prospector, then click **Load template**. Select a row to change the number installed, size or tier. A hull space (HS) is 50 tonnes. More armour and longer deployments add weight. Click **Name** to type up to 12 letters or digits, then press Enter.
2. Gold components are prototypes. Select one and start research with idle labs. Your class can be registered immediately. It needs certification before tooling. Other classes sharing the same component get the benefit too. Library arrows let you reuse designs. **Prefabricate** optionally produces parts with factory priority 3. Stores reduce the next matching build's price and time.
3. **Register class and open yards** saves a fixed design. Choose **Retool**, run the clock, then **Build**. The first yard needs tooling. Similar variants can share it when their estimated conversion alloy is within 20% of the original price. Each yard starts at 1,200 t with one slipway. Expand for larger ships or add slipways for parallel construction. You can turn off the Cinder time limit in the left panel if you want to run quickly despite a supply deadline.
4. In **Fleet**, check which group received the hull. Pick **Survey Vesper**, dispatch and queue **Mine Vesper**. The ship returns to Haven between missions. Watch the group cross the map and check cargo and wear on its return. A second ship can join at Haven. The slowest hull sets speed. Slow down to stretch fuel, or bring a tender. Supply bays store spares and shuttle bays permit sharing.
5. For a patrol, try **Arsenal** in the naval yard. Open **Loadout** in Designer to tune the missile and compare classes. Higher payload reduces magazine capacity. Active radar supplies a shared track. Fire control limits each shooter's reach. Use the arrows beside **Operations report** to change fire orders before or during interception. Use a slow clock to follow the four six-hour exchanges. A salvage arm recovers wrecks as drive metal.
6. In **Shipyard**, select a class and **Open a copy in Designer** for a revision. Register it and select the docked hull for **Refit**. Changing missile designs empties the magazine. **Replenish** restores ammunition and spares. **Overhaul** also repairs damage and resets wear. **Quick freighter** preserves the earlier Kestrel workflow and fleet.

## Scope and tests

The game uses fixed destinations. Jump capacity gates Ilex missions within this scenario. Carrier sorties, tanker support and combat use group-level calculations. Independent fighter flight plans, arbitrary moving intercepts, strategic AI empires and detailed internal damage remain future work. Saves include registered classes and accepted orders. Unregistered editor drafts are temporary.

The [Aurora launch notes](https://aurora4x.com/t/aurora-v1-0-0-launch-documentation/40) informed the distinction between prototypes and certified parts, as well as missile design. The [tooling discussion](https://aurora4x.com/t/shipyard-flexibility-tech/570) and [carrier design thread](https://aurora4x.com/t/carrier-designs/542) informed yard compatibility and support roles. Values and timing are tuned for Meridian.

Run `cargo test -p meridian` for the campaign, industry, ship design, research, yard, logistics, combat and replay tests.
