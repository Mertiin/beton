use super::*;

#[derive(Default)]
pub struct Designer {
    pub(super) quick: bool,
    pub(super) bureau: super::bureau::Bureau,
    pub(super) stock: bool,
    pub navigate: Option<usize>,
    edit: Option<Part>,
    draft: Blueprint,
    selected: usize,
    ship: usize,
}

pub(super) fn picker(s: &mut Screen, x: i32, y: i32, width: i32, name: &str) -> isize {
    s.center(x + width / 2, y + 7, name, WHITE, 1);
    let left = button(s, x, y, 30, "<", false);
    let right = button(s, x + width - 30, y, 30, ">", false);
    right as isize - left as isize
}
pub(super) fn shift(n: usize, d: isize, len: usize) -> usize {
    (n as isize + d).rem_euclid(len as isize) as usize
}
fn summary(s: &mut Screen, x: i32, y: i32, a: Specs) {
    for (i, line) in [
        format!(
            "{} t loaded     /     {} km/s     /     {} t cargo",
            a.mass, a.speed, a.cargo
        ),
        format!(
            "Lumen round trip    {}    /    {} of {} propellant",
            days(a.cycle),
            a.fuel,
            a.tank
        ),
        format!(
            "{} t alloy    +    {} t metal    /    {} to build",
            a.alloy,
            a.metal,
            days(a.time)
        ),
    ]
    .iter()
    .enumerate()
    {
        s.text(
            x,
            y + i as i32 * 28,
            line,
            if i == 2 { MINT } else { TEXT },
            1,
        )
    }
}
impl Designer {
    pub(super) fn draw(&mut self, s: &mut Screen, w: &World) -> Option<Policy> {
        let e = &w.industry;
        let r = &e.registry;
        let mut order = None;
        s.rect(294, 210, 372, 458, PANEL);
        s.text(314, 228, "01    Component workshop", WHITE, 2);
        let b = &mut self.draft;
        let mut p = self.edit.unwrap_or(r.parts[b.parts[0]]);
        for i in 0..3 {
            if button(s, 314 + i as i32 * 112, 267, 106, TYPES[i], p.kind == i) {
                p = r.parts[b.parts[i]]
            }
        }
        s.text(314, 327, "Size    /    modules", TEXT, 1);
        s.text(
            314,
            374,
            ["Power setting", "Tank density", "Packing density"][p.kind],
            TEXT,
            1,
        );
        p.size = (p.size + adjust(s, 535, 320, p.size) as i64).clamp(1, 6);
        p.rating = (p.rating + adjust(s, 535, 367, p.rating) as i64).clamp(1, 5);
        self.edit = Some(p);
        s.rect(314, 418, 330, 1, BORDER);
        s.text(314, 437, &p.name(), MINT, 2);
        s.text(
            314,
            470,
            &match p.kind {
                0 => format!(
                    "{} thrust    /    {} propellant per day",
                    p.output(),
                    p.burn()
                ),
                1 => format!("{} propellant capacity", p.output()),
                _ => format!("{} t cargo capacity", p.output()),
            },
            WHITE,
            1,
        );
        s.text(
            314,
            501,
            &format!(
                "{} t dry    /    {} t alloy    +    {} t metal",
                p.mass(),
                p.alloy(),
                p.metal()
            ),
            TEXT,
            1,
        );
        s.text(
            314,
            544,
            if p.kind == 0 {
                "More power increases fuel burn."
            } else {
                "Higher density costs more drive metal."
            },
            DIM,
            1,
        );
        let found = r.parts.iter().position(|v| *v == p);
        let fitted = found == Some(b.parts[p.kind]);
        if button(
            s,
            314,
            606,
            330,
            if fitted {
                "Already fitted"
            } else if found.is_some() {
                "Fit existing component"
            } else {
                "Save component and fit"
            },
            !fitted,
        ) && !fitted
        {
            if let Some(i) = found {
                b.parts[p.kind] = i
            } else {
                order = Some(Policy::Part(p))
            }
        }
        s.rect(683, 210, 561, 458, PANEL);
        s.text(705, 228, "02    Class assembly", WHITE, 2);
        if button(s, 1107, 222, 115, "Reset fit", false) {
            *b = Blueprint::default();
            self.edit = None
        }
        s.text(705, 274, "Fitted component", DIM, 1);
        s.text(1115, 274, "Quantity", DIM, 1);
        for i in 0..3 {
            let y = 302 + i as i32 * 49;
            let index = b.parts[i];
            let dir = picker(s, 705, y, 254, &r.parts[index].name());
            if dir != 0 {
                let mut next = index;
                loop {
                    next = shift(next, dir, r.parts.len());
                    if r.parts[next].kind == i {
                        break;
                    }
                }
                b.parts[i] = next;
                self.edit = Some(r.parts[next]);
            }
            if button(s, 970, y, 85, "Edit", false) {
                self.edit = Some(r.parts[index])
            }
            b.counts[i] = (b.counts[i] + adjust(s, 1114, y, b.counts[i]) as i64).clamp(1, 6);
        }
        s.rect(705, 451, 517, 1, BORDER);
        s.text(
            705,
            464,
            "Hull includes 100 t of structure and crew spaces",
            DIM,
            1,
        );
        if let Some(a) = r.specs(*b, e.done(3)) {
            summary(s, 705, 495, a);
            if let Some(msg) = a.issue() {
                s.text(705, 611, msg, GOLD, 2)
            } else {
                let saved = r.classes.iter().position(|v| v == b);
                let id = saved.unwrap_or(r.classes.len());
                s.text(
                    705,
                    612,
                    &format!(
                        "Kestrel {}    /    {}",
                        id + 1,
                        if saved.is_some() {
                            "Registered"
                        } else {
                            "Draft"
                        }
                    ),
                    WHITE,
                    2,
                );
                if button(
                    s,
                    970,
                    606,
                    252,
                    if saved.is_some() {
                        "Open in Shipyard"
                    } else {
                        "Save class and open Shipyard"
                    },
                    true,
                ) {
                    self.stock = false;
                    self.selected = id;
                    self.navigate = Some(3);
                    if saved.is_none() {
                        order = Some(Policy::Class(*b))
                    }
                }
            }
        }
        if matches!(order, Some(Policy::Part(_))) {
            b.parts[p.kind] = r.parts.len();
        }
        order
    }
    pub(super) fn yard(&mut self, s: &mut Screen, w: &World) -> Option<Policy> {
        let e = &w.industry;
        let r = &e.registry;
        let mut order = None;
        s.rect(294, 210, 950, 216, PANEL);
        s.text(314, 229, "Commercial slipway", WHITE, 2);
        if r.classes.is_empty() {
            s.text(
                314,
                279,
                "Open Designer to fit components and save your first class.",
                TEXT,
                2,
            );
            s.text(
                314,
                325,
                "Standard service tracks the initial freighter and stock shuttles.",
                DIM,
                1,
            );
        } else {
            let d = picker(
                s,
                314,
                262,
                323,
                &format!(
                    "Kestrel {}    /    {} classes",
                    self.selected + 1,
                    r.classes.len()
                ),
            );
            self.selected = shift(self.selected, d, r.classes.len());
            let a = r.class(self.selected, e.done(3));
            summary(s, 314, 318, a);
            if button(s, 665, 262, 150, "Edit a copy", false) {
                self.navigate = Some(4);
                self.draft = r.classes[self.selected];
                self.edit = None;
            }
            if e.yard > 0 {
                let (name, total) = if let Some(id) = r.building {
                    (format!("Kestrel {}", id + 1), r.class(id, false).time)
                } else {
                    ("Standard shuttle".into(), HULL_TIME)
                };
                s.text(864, 266, &format!("Building    /    {name}"), WHITE, 2);
                s.text(864, 314, &format!("{} remaining", days(e.yard)), MINT, 1);
                bar(s, 864, 354, 335, total - e.yard, total);
            } else if let Some(msg) = w.shortage(a.alloy, a.metal) {
                s.text(864, 279, &msg, GOLD, 2)
            } else if button(s, 864, 262, 335, "Build selected class", true) {
                order = Some(Policy::Construct(self.selected))
            }
        }
        s.rect(294, 443, 950, 225, PANEL);
        s.text(
            314,
            462,
            &format!("Custom fleet    /    {} commissioned", r.fleet.len()),
            WHITE,
            2,
        );
        s.text(
            865,
            464,
            &format!("Haven depot    /    {} propellant", w.depot_prop / DAY),
            TEXT,
            1,
        );
        if !r.fleet.is_empty() {
            let d = picker(
                s,
                314,
                508,
                323,
                &format!(
                    "Ship {}    /    Kestrel {}",
                    self.ship + 1,
                    r.fleet[self.ship].class + 1
                ),
            );
            self.ship = shift(self.ship, d, r.fleet.len());
            let v = &r.fleet[self.ship];
            let a = r.class(v.class, false);
            s.text(
                314,
                557,
                &format!(
                    "{} t delivered    /    {} t per trip    /    {} propellant per trip",
                    v.delivered, a.cargo, a.fuel
                ),
                TEXT,
                1,
            );
            if let Some(t) = v.due {
                s.text(
                    664,
                    515,
                    &format!("Returns in {}", days(t - w.now)),
                    MINT,
                    1,
                );
                bar(s, 314, 590, 885, a.cycle - (t - w.now), a.cycle);
            } else {
                s.text(664, 515, "Docked at Haven", MINT, 1)
            }
            if v.due.is_none() && (!w.surveyed || e.lumen == 0 || w.depot_prop < a.fuel * DAY) {
                s.text(
                    865,
                    516,
                    if !w.surveyed {
                        "Survey Lumen first"
                    } else if e.lumen == 0 {
                        "Deposit depleted"
                    } else {
                        "Insufficient propellant"
                    },
                    GOLD,
                    1,
                );
            } else if button(
                s,
                865,
                508,
                334,
                if v.repeat {
                    "Dock after delivery"
                } else if v.due.is_some() {
                    "Resume repeat trips"
                } else {
                    "Start Lumen service"
                },
                true,
            ) {
                order = Some(Policy::Service(self.ship))
            }
        } else {
            s.text(
                314,
                523,
                "Completed ships dock here. Select a vessel to start regular ore deliveries.",
                TEXT,
                1,
            )
        }
        if w.surveyed {
            s.text(
                314,
                620,
                &format!(
                    "Lumen    /    {} t remaining. Each departure draws propellant from Haven.",
                    e.lumen
                ),
                DIM,
                1,
            )
        } else if let Some(t) = w.scan_due {
            s.text(
                314,
                620,
                &format!("Lumen survey completes in {}", days(t - w.now)),
                GOLD,
                1,
            )
        } else {
            s.text(
                314,
                620,
                "Survey Lumen with S before starting ore service.",
                GOLD,
                1,
            );
        }
        order
    }
}
