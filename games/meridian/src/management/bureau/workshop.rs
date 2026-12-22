use super::*;
pub(super) struct Bench {
    pub(super) tune: Tune,
    kind: usize,
    size: i64,
    rating: i64,
    pub(super) index: usize,
}
impl Default for Bench {
    fn default() -> Self {
        Self {
            tune: Default::default(),
            kind: 11,
            size: 1,
            rating: 1,
            index: 0,
        }
    }
}
impl Bench {
    pub(super) fn load(&mut self, q: Project) {
        self.kind = q.kind;
        self.size = q.size;
        self.rating = q.rating;
        self.tune = q.tune.unwrap_or_default();
    }
    fn design(&self, n: &Navy) -> Project {
        let mut tune = self.tune;
        if tune.tag[0] == 0 {
            let mut id = n.catalog.len() + 1;
            while n.catalog.iter().any(|q| q.label() == format!("MK{id:04}")) {
                id += 1
            }
            let name = format!("MK{id:04}");
            tune.tag[..name.len()].copy_from_slice(name.as_bytes())
        }
        Project {
            kind: self.kind,
            size: self.size,
            rating: self.rating,
            tune: Some(tune),
        }
    }
}
fn knobs(i: usize) -> [&'static str; 4] {
    match i {
        0 => [
            "Engine size",
            "Power rating",
            "Overdrive",
            "Fuel efficiency",
        ],
        7..=9 => ["Aperture", "Sensitivity", "Range gain", "Tracking"],
        11 => ["Calibre", "Energy level", "Focus", "Capacitor"],
        12 => ["Tube size", "Feed rating", "Burst size", "Reload drive"],
        18 => ["Mount size", "Tracking", "Interception", "Miniaturisation"],
        MISSILE => ["Payload", "Motor", "Endurance", "Guidance"],
        _ => ["Unit size", "Technology", "Output boost", "Miniaturisation"],
    }
}
impl Bureau {
    pub(super) fn workshop(&mut self, s: &mut Screen, w: &World) {
        let n = &w.industry.navy;
        let b = &mut self.work;
        s.rect(294, 202, 210, 478, PANEL);
        s.rect(515, 202, 367, 478, PANEL);
        s.rect(893, 202, 351, 478, PANEL);
        let kinds = [
            11, 12, MISSILE, 18, 9, 8, 7, 10, 14, 13, 17, 0, 1, 2, 3, 4, 5, 6, 15, 16, 19, 20,
        ];
        for (row, k) in kinds.into_iter().enumerate() {
            let y = 210 + row as i32 * 21;
            let over = inside(s.mouse, 295, y, 208, 21);
            if over && s.click {
                b.kind = k;
                b.tune = Tune::default();
                b.size = 1;
                b.rating = 1;
                if k == MISSILE {
                    b.size = 2;
                    b.tune.a = 2
                }
            }
            if over || k == b.kind {
                s.rect(295, y, 208, 21, if k == b.kind { 0x275674 } else { BORDER })
            }
            s.text(
                307,
                y + 2,
                match k {
                    MISSILE => "Missile",
                    11 => "Beam weapon",
                    _ => MODULES[k].0,
                },
                if row < 5 { MINT } else { TEXT },
                1,
            )
        }
        let k = b.kind;
        if k == 11 {
            let d = picker(s, 533, 216, 330, BEAMS[b.tune.model as usize]);
            b.tune.model = shift(b.tune.model as usize, d, 4) as u8
        } else {
            head(s, 533, 219, b.design(n).family())
        }
        let name = b.tune.name();
        let label = if self.naming {
            format!("{name}_   /   Enter to finish")
        } else if name.is_empty() {
            "Click to name your design".to_string()
        } else {
            format!("Name    /    {name}")
        };
        if button(s, 533, 259, 330, &label, self.naming) {
            self.naming = !self.naming
        } else if s.click {
            self.naming = false
        }
        let labels = knobs(k);
        let mut a = i64::from(b.tune.a);
        let mut d = i64::from(b.tune.b);
        step(
            s,
            533,
            306,
            labels[0],
            &mut b.size,
            1,
            if k == MISSILE { 6 } else { 8 },
        );
        step(
            s,
            533,
            344,
            labels[1],
            &mut b.rating,
            1,
            if k == MISSILE { 6 } else { 5 },
        );
        step(s, 533, 382, labels[2], &mut a, 1, 5);
        step(s, 533, 420, labels[3], &mut d, 1, 5);
        b.tune.a = a as u8;
        b.tune.b = d as u8;
        let p = b.design(n);
        let m = p.mount(1);
        s.rect(533, 467, 330, 1, BORDER);
        if k == MISSILE {
            let r = p.round();
            line(
                s,
                533,
                481,
                "Size / damage",
                format!("{} / {}", r.size(), r.damage()),
            );
            line(s, 533, 508, "Range", format!("{} M km", r.range()));
            line(s, 533, 535, "Speed", format!("{} km/s", r.speed()));
        } else {
            s.text(
                533,
                481,
                &format!(
                    "{} t    /    {} alloy    /    {} metal",
                    m.mass(k),
                    m.alloy(k),
                    m.metal(k)
                ),
                TEXT,
                1,
            );
            s.text(
                533,
                508,
                &format!("{} {}", m.unit(k), MODULES[k].1),
                MINT,
                1,
            );
            let hint = match k {
                0 => format!("{} propellant per day", m.burn()),
                7..=9 => format!(
                    "Tracking {}   /   Higher tracking costs range",
                    m.tracking()
                ),
                11 => format!(
                    "{} M km    /    {} power    /    {} h cycle",
                    m.reach(),
                    m.draw(),
                    6 * m.cooldown(k)
                ),
                12 => format!(
                    "Max round {}    /    {} h cycle",
                    m.capacity(),
                    6 * m.cooldown(k)
                ),
                _ => "More output adds mass and cost.".into(),
            };
            s.text(533, 535, &hint, DIM, 1);
        }
        s.text(
            533,
            570,
            &format!("{}    /    {} research points", p.label(), p.points()),
            WHITE,
            1,
        );
        let duplicate = n.catalog.iter().position(|q| q.label() == p.label());
        if let Some(id) = duplicate {
            if n.catalog[id] == p {
                if button(s, 533, 619, 330, "Select saved design", false) {
                    b.index = id
                }
            } else {
                s.text(533, 621, "Choose a new name to save a revision.", GOLD, 1)
            }
        } else if button(s, 533, 619, 330, "Create prototype", true) {
            self.actions = Some(Command::Create(p));
            b.index = n.catalog.len();
            b.load(p);
            return;
        }
        head(
            s,
            910,
            219,
            &format!("My designs    /    {}", n.catalog.len()),
        );
        if !n.catalog.is_empty() {
            b.index = b.index.min(n.catalog.len() - 1);
            let dir = picker(s, 910, 260, 315, &n.catalog[b.index].label());
            b.index = shift(b.index, dir, n.catalog.len());
            if dir != 0 {
                b.load(n.catalog[b.index])
            }
            let q = n.catalog[b.index];
            s.text(
                910,
                307,
                &format!(
                    "{}    /    {}",
                    q.family(),
                    if n.approved(q) {
                        "Certified"
                    } else {
                        "Prototype"
                    }
                ),
                if n.approved(q) { MINT } else { GOLD },
                1,
            );
            if button(s, 910, 345, 315, "Edit a copy", false) {
                b.load(q);
                b.tune.tag = [0; 12]
            }
            if button(s, 910, 387, 315, "Fit to current class", false) {
                q.fit(&mut self.draft);
                self.kind = q.kind.min(SYSTEMS - 1);
                self.loadout = q.kind == MISSILE;
                self.nav = Some(4)
            }
            if matches!(q.kind, 11 | 12 | MISSILE) {
                if button(s, 910, 429, 315, "Fit with support systems", false) {
                    let p = &mut self.draft;
                    q.fit(p);
                    for &i in &[8, 9] {
                        p.fit[i].count = p.fit[i].count.max(1)
                    }
                    if q.kind == 11 {
                        let needed = p.fit[11].count * p.fit[11].draw() + p.fit[14].output(14) / 2;
                        let supply = p.fit[10].unit(10);
                        p.fit[10].count =
                            p.fit[10].count.max((needed + supply - 1) / supply).min(16)
                    } else {
                        p.fit[13].count = p.fit[13].count.max(1);
                        let tube = &mut p.fit[12];
                        tube.count = tube.count.max(1);
                        if tube.capacity() < p.round.size() {
                            *tube = Mount {
                                count: tube.count,
                                ..Default::default()
                            }
                        }
                    }
                    self.kind = if q.kind == MISSILE { 12 } else { q.kind };
                    self.loadout = false;
                    self.nav = Some(4)
                }
                s.text(
                    910,
                    469,
                    if q.kind == 11 {
                        "Adds radar, control and reactor capacity."
                    } else {
                        "Adds radar, control, launcher and magazine."
                    },
                    DIM,
                    1,
                );
            }
            if !n.approved(q) && n.project.is_none() {
                if w.industry.free_labs() > 0 {
                    if button(
                        s,
                        910,
                        548,
                        315,
                        &format!("Research {}   /   {} RP", q.label(), q.points()),
                        true,
                    ) {
                        self.actions = Some(Command::Research(q))
                    }
                } else {
                    s.text(910, 551, "Free up labs in Research.", GOLD, 1)
                }
            } else if n.approved(q) && q.kind != MISSILE && n.project.is_none() {
                if let Some((a, m, _)) = w.batch_cost(q, 1) {
                    if n.batch.is_some() {
                        s.text(910, 545, "Factory batch in progress", DIM, 1)
                    } else if let Some(msg) = w.shortage(a, m) {
                        s.text(910, 545, &msg, GOLD, 1)
                    } else if button(
                        s,
                        910,
                        545,
                        315,
                        &format!("Build one   /   {a} alloy + {m} metal"),
                        true,
                    ) {
                        self.actions = Some(Command::Fabricate(q, 1))
                    }
                    s.text(
                        910,
                        594,
                        &format!("In stores    {}", n.inventory(q)),
                        TEXT,
                        1,
                    )
                }
            }
        } else {
            for (i, t) in [
                "1   Pick a part or weapon on the left.",
                "2   Adjust its design and give it a name.",
                "3   Create a prototype to save it here.",
                "4   Research it before building the ship.",
            ]
            .iter()
            .enumerate()
            {
                s.text(910, 282 + i as i32 * 40, t, TEXT, 1)
            }
        }
        if let Some(q) = n.project {
            s.text(
                910,
                521,
                &format!("Research    /    {}", q.label()),
                MINT,
                1,
            );
            bar(s, 910, 553, 310, n.progress, q.points() * DAY);
            s.text(910, 583, "Labs", TEXT, 1);
            let delta = adjust(s, 1088, 576, n.labs);
            if delta != 0 {
                self.actions = Some(Command::Labs(delta))
            }
            s.text(
                910,
                627,
                &format!("{} / {} RP", n.progress / DAY, q.points()),
                DIM,
                1,
            )
        } else {
            s.text(
                910,
                639,
                "Fit prototypes now. Build after research.",
                DIM,
                1,
            )
        }
    }
}
