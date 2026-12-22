use crate::{Policy, World, DAY};
use serde::{Deserialize, Serialize};

pub const TYPES: [&str; 3] = ["Drive", "Tank", "Hold"];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub kind: usize,
    pub size: i64,
    pub rating: i64,
}
impl Part {
    pub fn valid(self) -> bool {
        self.kind < 3 && (1..=6).contains(&self.size) && (1..=5).contains(&self.rating)
    }
    pub fn name(self) -> String {
        format!("{} {}-{}", TYPES[self.kind], self.size, self.rating)
    }
    pub fn mass(self) -> i64 {
        self.size * [25, 10, 15][self.kind]
    }
    pub fn output(self) -> i64 {
        self.size * (self.rating + 3) * [40, 50, 5][self.kind]
    }
    pub fn burn(self) -> i64 {
        if self.kind == 0 {
            self.size * (10 + self.rating * self.rating)
        } else {
            0
        }
    }
    pub fn alloy(self) -> i64 {
        self.size * ([10, 4, 6][self.kind] + self.rating)
    }
    pub fn metal(self) -> i64 {
        self.size * ([6, 0, 1][self.kind] + self.rating * self.rating / 2)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blueprint {
    pub parts: [usize; 3],
    pub counts: [i64; 3],
}
impl Default for Blueprint {
    fn default() -> Self {
        Self {
            parts: [0, 1, 2],
            counts: [1, 1, 2],
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Specs {
    pub mass: i64,
    pub thrust: i64,
    pub tank: i64,
    pub cargo: i64,
    pub speed: i64,
    pub cycle: i64,
    pub fuel: i64,
    pub alloy: i64,
    pub metal: i64,
    pub time: i64,
}
impl Specs {
    pub fn issue(self) -> Option<&'static str> {
        if self.mass > 1200 {
            Some("Over slipway limit of 1200 t")
        } else if self.tank < self.fuel {
            Some("Increase tank capacity for Lumen")
        } else {
            None
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vessel {
    pub class: usize,
    pub due: Option<i64>,
    pub repeat: bool,
    pub delivered: i64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registry {
    pub parts: Vec<Part>,
    pub classes: Vec<Blueprint>,
    pub building: Option<usize>,
    pub fleet: Vec<Vessel>,
}
impl Default for Registry {
    fn default() -> Self {
        Self {
            parts: [3, 2, 4]
                .into_iter()
                .enumerate()
                .map(|(kind, size)| Part {
                    kind,
                    size,
                    rating: 2,
                })
                .collect(),
            classes: vec![],
            building: None,
            fleet: vec![],
        }
    }
}
impl Registry {
    pub fn specs(&self, b: Blueprint, compact: bool) -> Option<Specs> {
        let mut s = Specs {
            mass: 100,
            alloy: 30,
            metal: 4,
            ..Default::default()
        };
        let mut burn = 0;
        for i in 0..3 {
            let p = *self.parts.get(b.parts[i])?;
            let n = b.counts[i];
            if p.kind != i || !(1..=6).contains(&n) {
                return None;
            }
            s.mass += n * p.mass();
            s.alloy += n * p.alloy();
            let metal = n * p.metal();
            s.metal += if compact && i == 0 {
                (metal * 3 + 4) / 5
            } else {
                metal
            };
            burn += n * p.burn();
            let out = n * p.output();
            match i {
                0 => s.thrust = out,
                1 => s.tank = out,
                _ => s.cargo = out,
            }
        }
        s.mass += s.cargo;
        s.speed = 1000 * s.thrust / s.mass;
        let travel = (864_000_000 + s.speed - 1) / s.speed;
        s.cycle = travel + DAY;
        s.fuel = (travel * burn + DAY - 1) / DAY;
        s.time = (s.alloy + s.mass / 10) * DAY / 24;
        Some(s)
    }
    pub fn class(&self, id: usize, compact: bool) -> Specs {
        self.specs(self.classes[id], compact).unwrap()
    }
}
impl World {
    pub(crate) fn design_order(&mut self, action: Policy) -> bool {
        let e = &self.industry;
        let r = &e.registry;
        match action {
            Policy::Part(p) if p.valid() && !r.parts.contains(&p) => {
                self.industry.registry.parts.push(p);
                self.note(format!("{} added to component library", p.name()));
            }
            Policy::Class(b)
                if !r.classes.contains(&b)
                    && r.specs(b, e.done(3)).is_some_and(|s| s.issue().is_none()) =>
            {
                let id = r.classes.len() + 1;
                self.industry.registry.classes.push(b);
                self.note(format!("Kestrel {id} class available in Shipyard"));
            }
            Policy::Construct(id) if e.yard == 0 && id < r.classes.len() => {
                let s = r.class(id, e.done(3));
                if self.shortage(s.alloy, s.metal).is_some() {
                    return false;
                }
                let e = &mut self.industry;
                e.spent += s.alloy;
                e.metal -= s.metal * DAY;
                e.registry.building = Some(id);
                e.yard = s.time;
                self.note(format!("Kestrel {} construction started", id + 1));
            }
            Policy::Service(i) if i < r.fleet.len() => {
                let ship = &r.fleet[i];
                let s = r.class(ship.class, false);
                let mut due = ship.due;
                if due.is_none() {
                    if !self.surveyed || e.lumen == 0 || self.depot_prop < s.fuel * DAY {
                        return false;
                    }
                    self.depot_prop -= s.fuel * DAY;
                    due = Some(self.now + s.cycle);
                }
                let v = &mut self.industry.registry.fleet[i];
                v.due = due;
                v.repeat = !v.repeat;
                let repeat = v.repeat;
                self.note(format!(
                    "Ship {}: {}",
                    i + 1,
                    if repeat {
                        "Lumen service enabled"
                    } else {
                        "Dock after delivery"
                    }
                ));
            }
            _ => return false,
        }
        true
    }
    pub(crate) fn custom_arrivals(&mut self) {
        let e = &mut self.industry;
        let r = &mut e.registry;
        for i in 0..r.fleet.len() {
            if r.fleet[i].due != Some(self.now) {
                continue;
            }
            let s = r.class(r.fleet[i].class, false);
            let v = &mut r.fleet[i];
            let tons = s.cargo.min(e.lumen);
            e.lumen -= tons;
            self.received += tons * DAY;
            v.delivered += tons;
            self.log.push((
                self.now,
                format!("Ship {} delivered {tons} t of Lumen ore", i + 1),
            ));
            if v.repeat && e.lumen > 0 && self.depot_prop >= s.fuel * DAY {
                self.depot_prop -= s.fuel * DAY;
                v.due = Some(self.now + s.cycle);
            } else {
                v.repeat = false;
                v.due = None;
            }
        }
    }
}
