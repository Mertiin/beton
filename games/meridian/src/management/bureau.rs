use super::designer::{picker, shift};
use super::*;
mod workshop;
pub(super) struct Bureau {
    draft: Plan,
    work: workshop::Bench,
    pub(super) naming: bool,
    kind: usize,
    class: usize,
    yard: usize,
    ship: usize,
    group: usize,
    mission: usize,
    template: usize,
    loadout: bool,
    compare: usize,
    library: usize,
    actions: Option<Command>,
    nav: Option<usize>,
}
impl Default for Bureau {
    fn default() -> Self {
        Self {
            draft: Plan::preset(0),
            work: Default::default(),
            naming: false,
            kind: 0,
            class: 0,
            yard: 0,
            ship: 0,
            group: 0,
            mission: 0,
            template: 0,
            loadout: false,
            compare: 0,
            library: 0,
            actions: None,
            nav: None,
        }
    }
}
fn line(s: &mut Screen, x: i32, y: i32, label: &str, val: impl std::fmt::Display) {
    s.text(x, y, label, DIM, 1);
    s.text(x + 149, y, &val.to_string(), WHITE, 1);
}
fn choice(s: &mut Screen, x: i32, y: i32, w: i32, label: &str, idx: &mut usize, len: usize) {
    let d = picker(s, x, y, w, label);
    *idx = shift(*idx, d, len)
}
fn step(s: &mut Screen, x: i32, y: i32, label: &str, v: &mut i64, min: i64, max: i64) {
    s.text(x, y + 6, label, TEXT, 1);
    *v = (*v + adjust(s, x + 166, y, *v) as i64).clamp(min, max)
}
fn head(s: &mut Screen, x: i32, y: i32, t: &str) {
    s.text(x, y, t, MINT, 2)
}
fn price(j: Job) -> String {
    format!(
        "{} alloy  +  {} metal    /    {}",
        j.alloy,
        j.metal,
        days(j.duration)
    )
}
impl Bureau {
    pub(super) fn typing(&mut self, k: &beton::Input, page: usize) -> bool {
        if !self.naming {
            return false;
        }
        use beton::Key::*;
        let tag = if page == 6 {
            &mut self.work.tune.tag
        } else {
            &mut self.draft.tag
        };
        if k.pressed(Enter) || k.pressed(Escape) {
            self.naming = false
        } else if k.pressed(Backspace) {
            if let Some(i) = tag.iter().rposition(|&b| b != 0) {
                tag[i] = 0
            }
        } else {
            for (b, key) in b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".iter().zip([
                KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN,
                KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ, Digit0,
                Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
            ]) {
                if k.pressed(key) {
                    if let Some(i) = tag.iter().position(|&v| v == 0) {
                        tag[i] = *b
                    }
                }
            }
        }
        true
    }

    pub(super) fn show(
        &mut self,
        s: &mut Screen,
        w: &World,
        page: usize,
    ) -> (Option<Command>, Option<usize>) {
        match page {
            6 => self.workshop(s, w),
            4 => self.design(s, w),
            3 => self.yards(s, w),
            _ => self.fleet(s, w),
        }
        (self.actions.take(), self.nav.take())
    }
    fn design(&mut self, s: &mut Screen, w: &World) {
        let e = &w.industry;
        let n = &e.navy;
        s.rect(294, 202, 245, 478, PANEL);
        s.rect(550, 202, 326, 478, PANEL);
        s.rect(887, 202, 357, 478, PANEL);
        s.text(305, 210, "SYSTEM", DIM, 0);
        for (i, key) in ["SIZE", "TIER", "QTY"].into_iter().enumerate() {
            s.center(440 + i as i32 * 37, 210, key, DIM, 0)
        }
        let p = &mut self.draft;
        for (i, &m) in p.fit.iter().enumerate() {
            let y = 232 + i as i32 * 21;
            let over = inside(s.mouse, 295, y, 243, 21);
            if over && s.click {
                self.kind = i;
                self.loadout = false;
                self.library = 0
            }
            if self.kind == i || over {
                s.rect(
                    295,
                    y,
                    243,
                    21,
                    if self.kind == i { 0x275674 } else { BORDER },
                )
            }
            let col = if m.count == 0 {
                DIM
            } else if n.approved(m.project(i)) {
                MINT
            } else {
                GOLD
            };
            s.text(
                305,
                y + 2,
                if i == 11 { "Beam weapon" } else { MODULES[i].0 },
                col,
                1,
            );
            for (j, val) in [m.size, m.rating, m.count].into_iter().enumerate() {
                s.center(440 + j as i32 * 37, y + 2, &val.to_string(), col, 1)
            }
        }
        if button(
            s,
            855,
            85,
            140,
            if self.loadout {
                "Components"
            } else {
                "Loadout"
            },
            self.loadout,
        ) {
            self.loadout = !self.loadout;
            self.naming = false
        }
        if self.loadout {
            self.ordnance(s, w);
            return;
        }
        let k = self.kind;
        let m = &mut p.fit[k];
        head(s, 566, 216, m.project(k).family());
        step(s, 566, 248, "Units installed", &mut m.count, 0, 16);
        if let Some(t) = m.tune {
            head(s, 566, 287, &t.name());
            if button(s, 566, 321, 286, "Edit copy in Parts", false) {
                self.work.load(m.project(k));
                self.nav = Some(6)
            }
        } else {
            step(s, 566, 285, "Unit size", &mut m.size, 1, 8);
            step(s, 566, 322, "Performance tier", &mut m.rating, 1, 5);
        }
        s.text(
            566,
            366,
            &format!(
                "Each   {} t    /    {} alloy    /    {} metal",
                m.mass(k),
                m.alloy(k),
                m.metal(k)
            ),
            TEXT,
            1,
        );
        s.text(
            566,
            390,
            &format!("{} {} per unit", m.unit(k), MODULES[k].1),
            MINT,
            1,
        );
        let q = m.project(k);
        let mut lib = vec![Mount {
            count: 1,
            ..Default::default()
        }];
        for a in n.plans.iter().map(|plan| plan.fit[k]) {
            if a.count > 0 && !lib.iter().any(|b| b.project(k) == a.project(k)) {
                lib.push(a)
            }
        }
        for a in n
            .catalog
            .iter()
            .chain(n.certified.iter())
            .filter(|a| a.kind == k)
        {
            if !lib.iter().any(|b| b.project(k) == *a) {
                lib.push(Mount {
                    count: 1,
                    tune: a.tune,
                    size: a.size,
                    rating: a.rating,
                })
            }
        }
        self.library = self.library.min(lib.len() - 1);
        let old = lib[self.library];
        choice(
            s,
            566,
            420,
            179,
            &old.tune.map_or_else(
                || format!("Library {}-{}", old.size, old.rating),
                |t| t.name(),
            ),
            &mut self.library,
            lib.len(),
        );
        if button(s, 753, 420, 107, "Fit", false) {
            *m = Mount {
                count: m.count.max(1),
                ..old
            }
        }
        s.rect(566, 469, 292, 1, BORDER);
        if let Some(research) = n.project {
            head(s, 566, 484, &research.label());
            let rate = n.labs * 5;
            s.text(
                566,
                511,
                &format!(
                    "{} / {} RP    {}",
                    n.progress / DAY,
                    research.points(),
                    if rate == 0 {
                        "Paused".into()
                    } else {
                        days((research.points() * DAY - n.progress) / rate)
                    }
                ),
                TEXT,
                1,
            );
            bar(s, 566, 541, 286, n.progress, research.points() * DAY);
            s.text(566, 568, "Assigned labs", DIM, 1);
            let d = adjust(s, 732, 561, n.labs);
            if d != 0 {
                self.actions = Some(Command::Labs(d))
            }
        } else if n.approved(q) {
            head(
                s,
                566,
                478,
                &format!("Certified    /    {} in stores", n.inventory(q)),
            );
            if let Some(b) = n.batch {
                s.text(
                    566,
                    512,
                    &format!("Factories    /    {} x{}", b.part.label(), b.count),
                    TEXT,
                    1,
                );
                if button(s, 566, 550, 290, "View production in Industry", false) {
                    self.nav = Some(1)
                }
            } else {
                let count = m.count.max(1);
                let (alloy, metal, _) = w.batch_cost(q, count).unwrap();
                s.text(
                    566,
                    512,
                    &format!("Batch    /    {alloy} alloy    +    {metal} metal"),
                    TEXT,
                    1,
                );
                if let Some(msg) = w.shortage(alloy, metal) {
                    s.text(566, 551, &msg, GOLD, 1)
                } else if button(
                    s,
                    566,
                    547,
                    290,
                    &format!("Prefabricate {count} in Industry"),
                    false,
                ) {
                    self.actions = Some(Command::Fabricate(q, count))
                }
            }
        } else {
            head(s, 566, 487, "Prototype");
            s.text(
                566,
                519,
                &format!("{} RP    /    {} idle labs", q.points(), e.free_labs()),
                TEXT,
                1,
            );
            if e.free_labs() > 0 && button(s, 566, 555, 290, "Research with idle labs", true) {
                self.actions = Some(Command::Research(q))
            }
        }
        let tag = std::str::from_utf8(&p.tag).unwrap().trim_matches('\0');
        let label = if self.naming {
            format!("{tag}_   /   Enter to finish")
        } else {
            format!(
                "Name   /   {}",
                if tag.is_empty() { HULLS[p.name] } else { tag }
            )
        };
        if button(s, 566, 599, 292, &label, self.naming) {
            self.naming = !self.naming
        } else if s.click {
            self.naming = false
        }
        s.text(566, 640, "Gold rows need component research.", GOLD, 1);
        choice(
            s,
            902,
            215,
            181,
            HULLS[self.template],
            &mut self.template,
            HULLS.len(),
        );
        if button(s, 1091, 215, 137, "Load template", false) {
            *p = Plan::preset(self.template);
            self.kind = 0
        }
        step(s, 903, 257, "Armour layers", &mut p.layers, 0, 12);
        step(s, 903, 294, "Months away", &mut p.months, 1, 36);
        let a = p.stats(e.done(3));
        head(
            s,
            903,
            338,
            &format!(
                "{}    /    {} t    /    {:.1} HS",
                if a.naval { "Naval" } else { "Civil" },
                a.mass,
                a.mass as f64 / 50.
            ),
        );
        for (i, (key, val)) in [
            (
                "Crew / quarters",
                format!("{}  /  {} t", a.crew, a.quarters),
            ),
            (
                "Speed / burn",
                format!("{} km/s  /  {} per D", a.speed, a.burn),
            ),
            (
                "Range / heat",
                format!("{} M km  /  {}", a.range, a.signature),
            ),
            ("Cargo / tanks", format!("{} t  /  {}", a.out[2], a.out[1])),
            ("Armour / shield", format!("{}  /  {}", a.armour, a.out[14])),
            ("Power / demand", format!("{}  /  {}", a.out[10], a.power)),
            (
                "Spares / missiles",
                format!("{}  /  {}", a.spares, a.out[13]),
            ),
            ("Alloy / metal", format!("{} t  /  {} t", a.alloy, a.metal)),
            ("Build time", days(a.time)),
        ]
        .iter()
        .enumerate()
        {
            line(s, 903, 368 + i as i32 * 23, key, val)
        }
        if let Some(msg) = a.issue() {
            s.text(903, 598, msg, GOLD, 1)
        } else {
            if let Some(missing) = n.missing(p) {
                if button(
                    s,
                    903,
                    586,
                    323,
                    &format!("Select prototype   /   {}", missing.label()),
                    false,
                ) {
                    if missing.kind == MISSILE {
                        self.work.load(missing);
                        self.work.index = n.catalog.iter().position(|q| *q == missing).unwrap_or(0);
                        self.nav = Some(6)
                    } else {
                        self.kind = missing.kind
                    }
                }
            } else {
                s.text(903, 594, "All components certified", MINT, 1)
            }
            let mut plan = *p;
            for m in &mut plan.fit {
                if m.count == 0 {
                    *m = Mount::default()
                }
            }
            let existing = n.plans.iter().position(|v| *v == plan);
            if button(
                s,
                903,
                630,
                323,
                if existing.is_some() {
                    "Open registered class"
                } else {
                    "Register class and open yards"
                },
                true,
            ) {
                self.class = existing.unwrap_or(n.plans.len());
                self.yard = a.naval as usize;
                if existing.is_none() {
                    self.actions = Some(Command::Register(plan))
                }
                self.nav = Some(3)
            }
        }
    }
    fn select_ship(&mut self, s: &mut Screen, n: &Navy, x: i32, y: i32, width: i32) {
        let v = &n.ships[self.ship];
        choice(
            s,
            x,
            y,
            width,
            &format!("Hull {}   /   {}", self.ship + 1, n.name(v.class)),
            &mut self.ship,
            n.ships.len(),
        )
    }
    fn ordnance(&mut self, s: &mut Screen, w: &World) {
        let n = &w.industry.navy;
        let p = &mut self.draft;
        head(s, 566, 216, "Missile design");
        let previous = p.round;
        let r = &mut p.round;
        step(s, 566, 255, "Payload", &mut r.payload, 1, 6);
        step(s, 566, 295, "Motor", &mut r.motor, 1, 6);
        step(s, 566, 335, "Endurance", &mut r.endurance, 1, 6);
        step(s, 566, 375, "Guidance", &mut r.guidance, 1, 6);
        line(
            s,
            566,
            425,
            "Size / damage",
            format!("{}  /  {}", r.size(), r.damage()),
        );
        line(s, 566, 455, "Speed", format!("{} km/s", r.speed()));
        line(s, 566, 485, "Reach", format!("{} M km", r.range()));
        s.text(566, 535, "Larger rounds reduce magazine capacity.", DIM, 1);
        s.text(566, 562, "Guidance helps against evasive targets.", DIM, 1);
        if button(s, 566, 620, 287, "Standard round", false) {
            *r = Round::default()
        }
        if p.round != previous {
            p.munition = None
        }
        if let Some(q) = p.munition {
            s.text(566, 583, &q.label(), MINT, 1)
        }
        let a = p.stats(w.industry.done(3));
        head(s, 903, 216, "Combat and class comparison");
        for (i, (key, val)) in [
            (
                "Active / passive",
                format!("{} / {} M km", a.out[8], a.out[7]),
            ),
            ("Control range", format!("{} M km", a.out[9])),
            ("Magazine", format!("{} missiles", a.out[13])),
            ("Salvo / craft", format!("{} / {}", a.out[12], a.out[17])),
            ("Beam / intercept", format!("{} / {}", a.out[11], a.out[18])),
            ("Shield / armour", format!("{} / {}", a.out[14], a.armour)),
        ]
        .iter()
        .enumerate()
        {
            line(s, 903, 254 + 26 * i as i32, key, val)
        }
        s.rect(903, 419, 323, 1, BORDER);
        let base = if n.plans.is_empty() {
            s.text(903, 440, "Compared with original template", DIM, 1);
            Plan::preset(p.name)
        } else {
            choice(
                s,
                903,
                433,
                323,
                &format!("vs {}", n.name(self.compare)),
                &mut self.compare,
                n.plans.len(),
            );
            n.plans[self.compare]
        };
        let b = base.stats(w.industry.done(3));
        line(
            s,
            903,
            480,
            "Mass / speed",
            format!("{:+} t  /  {:+} km/s", a.mass - b.mass, a.speed - b.speed),
        );
        line(
            s,
            903,
            510,
            "Range",
            format!("{:+} M km", a.range - b.range),
        );
        line(
            s,
            903,
            540,
            "Alloy / metal",
            format!("{:+} t  /  {:+} t", a.alloy - b.alloy, a.metal - b.metal),
        );
        if a.out[13] == 0 {
            s.text(903, 584, "Add a magazine to carry missiles.", GOLD, 1)
        }
        if button(s, 903, 620, 323, "Back to class design", true) {
            self.loadout = false
        }
    }
    fn yards(&mut self, s: &mut Screen, w: &World) {
        let e = &w.industry;
        let n = &e.navy;
        s.rect(294, 205, 370, 472, PANEL);
        s.rect(676, 205, 568, 472, PANEL);
        if button(s, 310, 220, 165, "Civil yard", self.yard == 0) {
            self.yard = 0
        }
        if button(s, 482, 220, 165, "Naval yard", self.yard == 1) {
            self.yard = 1
        }
        let y = self.yard;
        let d = &n.docks[y];
        line(s, 310, 270, "Capacity", format!("{} t", d.capacity));
        line(
            s,
            310,
            299,
            "Slipways in use",
            format!("{} / {}", d.jobs.len(), d.slips),
        );
        line(
            s,
            310,
            328,
            "Tooling",
            d.tool.map(|k| n.name(k)).unwrap_or("None".into()),
        );
        if !n.plans.is_empty() {
            choice(
                s,
                310,
                370,
                337,
                &n.name(self.class),
                &mut self.class,
                n.plans.len(),
            );
            let p = n.plans[self.class];
            let a = p.stats(e.done(3));
            s.text(
                310,
                420,
                &format!(
                    "{} yard    /    {} t    /    {} km/s",
                    if a.naval { "Naval" } else { "Civil" },
                    a.mass,
                    a.speed
                ),
                WHITE,
                1,
            );
            if let Some(q) = n.missing(&p) {
                s.text(310, 451, &format!("Prototype   /   {}", q.label()), GOLD, 1);
                if q.kind == MISSILE {
                    self.work.load(q);
                    self.work.index = n.catalog.iter().position(|v| *v == q).unwrap_or(0)
                } else {
                    self.kind = q.kind
                }
            } else {
                s.text(
                    310,
                    451,
                    &format!(
                        "Certified    /    {} parts from stores",
                        n.fitted_stock(&p).iter().map(|(_, qty)| qty).sum::<i64>()
                    ),
                    MINT,
                    1,
                )
            }
            if button(s, 310, 482, 337, "Open a copy in Designer", false) {
                self.draft = p;
                self.loadout = false;
                self.template = p.name;
                self.nav = Some(4)
            }
        } else if button(s, 310, 390, 337, "Design your first class", true) {
            self.nav = Some(4)
        }
        if !n.ships.is_empty() {
            s.text(310, 546, "Hull for refit or overhaul", DIM, 1);
            self.select_ship(s, n, 310, 574, 337);
            if button(s, 310, 625, 337, "Fleet command", false) {
                self.group = n.ships[self.ship].group.min(3);
                self.nav = Some(5)
            }
        }
        head(s, 694, 222, "Work orders");
        for (i, (name, t)) in [
            ("Retool", Task::Tool(self.class)),
            ("Build", Task::Build(self.class)),
            ("Refit", Task::Refit(self.ship, self.class)),
            ("Overhaul", Task::Overhaul(self.ship)),
            ("Replenish", Task::Replenish(self.ship)),
            ("Expand 500 t", Task::Expand),
            ("Add slipway", Task::Slip),
        ]
        .into_iter()
        .enumerate()
        {
            let h = 255 + i as i32 * 36;
            let (ok, msg) = match w.quote(y, t) {
                Err(reason) => (false, reason.to_string()),
                Ok(j) => {
                    if let Some(msg) = w.shortage(j.alloy, j.metal) {
                        (false, msg)
                    } else {
                        (true, price(j))
                    }
                }
            };
            if button(s, 694, h, 145, name, ok) && ok {
                self.actions = Some(Command::Yard(y, t))
            }
            s.text(856, h + 7, &msg, if ok { TEXT } else { DIM }, 1)
        }
        s.rect(694, 516, 527, 1, BORDER);
        if d.jobs.is_empty() {
            s.text(
                694,
                542,
                "Idle. Retool for a class, then start construction.",
                DIM,
                1,
            )
        }
        for (i, j) in d.jobs.iter().enumerate() {
            let h = 531 + i as i32 * 46;
            s.text(694, h, &n.task_name(j.task), WHITE, 1);
            s.text(1042, h, &format!("{} left", days(j.due - w.now)), MINT, 1);
            bar(
                s,
                694,
                h + 24,
                527,
                j.duration - (j.due - w.now),
                j.duration,
            )
        }
    }
    fn fleet(&mut self, s: &mut Screen, w: &World) {
        let n = &w.industry.navy;
        if n.ships.is_empty() {
            head(s, 310, 240, "No fleet hulls commissioned");
            s.text(310,283,"Register a class in Designer, retool its yard and build a ship. Quick freighters use their own service panel.",TEXT,1);
            if button(s, 310, 330, 240, "Open fleet yards", true) {
                self.nav = Some(3)
            }
            return;
        }
        s.rect(294, 204, 367, 474, PANEL);
        s.rect(673, 204, 571, 474, PANEL);
        self.select_ship(s, n, 310, 218, 335);
        let v = &n.ships[self.ship];
        let a = n.plans[v.class].stats(false);
        for (i, (key, val)) in [
            (
                "Group",
                if v.group == 4 {
                    "Reserve".into()
                } else {
                    format!("{}", v.group + 1)
                },
            ),
            ("Speed / crew", format!("{} km/s  /  {}", a.speed, a.crew)),
            ("Fuel / capacity", format!("{}  /  {}", v.fuel, a.out[1])),
            ("Spares / missiles", format!("{}  /  {}", v.spares, v.ammo)),
            (
                "Cargo / delivered",
                format!("{} t  /  {} t", v.cargo, v.tons),
            ),
            ("Wear / damage", format!("{}%  /  {}", v.wear, v.damage)),
            (
                "Status",
                if n.busy(self.ship) {
                    "In yard".into()
                } else if let Some(k) = v.disabled {
                    format!("{} offline", MODULES[k].0)
                } else {
                    format!("{:?}", n.groups[v.group].phase)
                },
            ),
        ]
        .iter()
        .enumerate()
        {
            line(s, 310, 265 + 27 * i as i32, key, val)
        }
        if button(s, 310, 468, 335, "Refit or overhaul in yard", false) {
            self.yard = a.naval as usize;
            self.class = v.class;
            self.nav = Some(3)
        }
        s.text(310, 520, "Assign docked hull to group", TEXT, 1);
        for i in 0..5 {
            if button(
                s,
                310 + 67 * i as i32,
                550,
                60,
                ["1", "2", "3", "4", "Res."][i],
                i == v.group,
            ) {
                self.actions = Some(Command::Group(self.ship, i));
                self.group = i.min(3)
            }
        }
        s.text(
            310,
            603,
            &format!("Depot    {} propellant", w.depot_prop / DAY),
            TEXT,
            1,
        );
        s.text(
            310,
            633,
            &format!(
                "Vesper    {} t wrecks    /    {} victories",
                n.salvage, n.victories
            ),
            DIM,
            1,
        );
        for g in 0..4 {
            let count = n.ships.iter().filter(|v| v.group == g).count();
            if button(
                s,
                689 + 135 * g as i32,
                218,
                129,
                &format!("Group {}   ({count})", g + 1),
                self.group == g,
            ) {
                self.group = g
            }
        }
        let g = self.group;
        let f = &n.groups[g];
        choice(
            s,
            689,
            270,
            535,
            MISSIONS[self.mission].title(),
            &mut self.mission,
            MISSIONS.len(),
        );
        let m = MISSIONS[self.mission];
        if let Some(t) = f.due {
            head(
                s,
                689,
                323,
                &format!("{}    /    {:?}", f.mission.title(), f.phase),
            );
            s.text(
                689,
                355,
                &format!(
                    "{} remaining    /    {} km/s",
                    days(t - w.now),
                    f.route.speed
                ),
                TEXT,
                1,
            );
            bar(s, 689, 382, 535, w.now - f.start, t - f.start);
            if f.queue.len() < 8 && button(s, 689, 406, 260, "Queue selected mission", true) {
                self.actions = Some(Command::Queue(g, m))
            }
            if button(s, 964, 406, 260, "Clear queue", false) {
                self.actions = Some(Command::Clear(g))
            }
            s.text(
                689,
                461,
                &format!(
                    "{} queued    /    Next   {}",
                    f.queue.len(),
                    f.queue.first().map(|m| m.title()).unwrap_or("None")
                ),
                TEXT,
                1,
            );
        } else {
            for (i, (label, value)) in [("Cruise %", f.pace), ("Reserve %", f.reserve)]
                .into_iter()
                .enumerate()
            {
                let x = 689 + i as i32 * 270;
                s.text(x, 326, label, DIM, 1);
                let d = adjust(s, x + 120, 320, value);
                if d != 0 {
                    self.actions = Some(if i == 0 {
                        Command::Pace(g, d)
                    } else {
                        Command::Reserve(g, d)
                    })
                }
            }
            match w.forecast(g, m) {
                Ok(r) => {
                    s.text(
                        689,
                        377,
                        &format!(
                            "{} km/s    /    {} round trip    /    {} fuel    /    {} heat",
                            r.speed,
                            days(r.duration()),
                            r.fuel,
                            r.heat
                        ),
                        WHITE,
                        1,
                    );
                    s.text(
                        689,
                        407,
                        &format!(
                            "Cargo {} t    /    Tanker {}    /    Supply transfer {}",
                            r.cargo, r.transfer, r.supplies
                        ),
                        DIM,
                        1,
                    );
                    if button(s, 689, 451, 535, "Dispatch group", true) {
                        self.actions = Some(Command::Sail(g, m))
                    }
                }
                Err(reason) => s.text(689, 391, reason, GOLD, 2),
            }
        }
        s.rect(689, 509, 535, 1, BORDER);
        head(s, 689, 528, "Operations report");
        let mode = picker(s, 971, 519, 252, DOCTRINES[f.doctrine]);
        if mode != 0 {
            self.actions = Some(Command::Doctrine(g, shift(f.doctrine, mode, 4)))
        }
        if let Some(c) = f.contact {
            s.text(
                689,
                630,
                &format!(
                    "Next exchange at {} M km    /    Incoming damage {}",
                    BANDS[c.round], c.damage
                ),
                GOLD,
                1,
            );
        }
        s.text(689, 563, &f.report, TEXT, 1);
        s.text(
            689,
            598,
            &format!(
                "Vesper    {}    /    Ilex    {}",
                if n.surveyed[0] {
                    format!("{} t", n.reserves[0])
                } else {
                    "Unknown".into()
                },
                if n.surveyed[1] {
                    format!("{} t", n.reserves[1])
                } else {
                    "Unknown".into()
                }
            ),
            DIM,
            1,
        );
        if f.contact.is_none() {
            s.text(
                689,
                630,
                "Use a slower cruise speed to cut fuel burn and heat.",
                DIM,
                1,
            );
        }
    }
}
