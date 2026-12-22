use crate::{World, DAY};
use serde::{Deserialize, Serialize};

pub const BUILD: [(&str, &str, i64, i64, i64); 5] = [
    ("Metal mine", "+2 t drive metal per day", 300, 35, 5),
    ("Factory", "+20 construction points per day", 500, 75, 15),
    ("Laboratory", "+1 research lab", 400, 60, 10),
    ("Refinery", "+50 t ore capacity per day", 450, 55, 10),
    (
        "Fuel plant",
        "+2 t camp fuel and 175 propellant per day",
        600,
        90,
        20,
    ),
];
pub const TECH: [(&str, &str, i64); 4] = [
    ("Ore sorting", "Process 25% more ore", 300),
    ("Deep drilling", "Cinder mines 60 t/day instead of 40", 450),
    ("Assembly lines", "Increase factory output by 25%", 600),
    ("Compact drives", "Reduce drive metal costs by 40%", 750),
];
pub const HULL_TIME: i64 = 12 * DAY;
pub const RETURN: i64 = 11 * DAY;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Policy {
    Navy(crate::Command),
    Build(usize),
    Cancel(usize),
    Weight(usize, i8),
    Labs(usize, i8),
    Hull,
    Link,
    Part(crate::Part),
    Class(crate::Blueprint),
    Construct(usize),
    Service(usize),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Industry {
    pub navy: crate::Navy,
    pub registry: crate::Registry,
    pub built: [i64; 5],
    pub work: [Option<i64>; 5],
    pub weights: [i64; 5],
    pub labs: [i64; 4],
    pub research: [i64; 4],
    pub metal: i64,
    pub spent: i64,
    pub fuel_fraction: i64,
    pub yard: i64,
    pub extra: i64,
    pub delivery: Option<i64>,
    pub lumen: i64,
    pub convoy: i64,
}
impl Default for Industry {
    fn default() -> Self {
        Self {
            navy: Default::default(),
            registry: Default::default(),
            built: [1, 5, 6, 2, 0],
            work: [None; 5],
            weights: [3, 2, 2, 2, 2],
            labs: [0; 4],
            research: [0; 4],
            metal: 100 * DAY,
            spent: 0,
            fuel_fraction: 0,
            yard: 0,
            extra: 0,
            delivery: None,
            lumen: 24000,
            convoy: 0,
        }
    }
}
impl Industry {
    pub fn done(&self, i: usize) -> bool {
        self.research[i] >= TECH[i].2 * DAY
    }
    pub fn free_labs(&self) -> i64 {
        self.built[2] - self.navy.labs - self.labs.iter().sum::<i64>()
    }
    pub fn capacity(&self) -> i64 {
        self.built[1] * if self.done(2) { 25 } else { 20 }
    }
    pub fn refine(&self) -> i64 {
        self.built[3] * 50 * if self.done(0) { 125 } else { 100 } / 100
    }
    pub fn hull_metal(&self) -> i64 {
        if self.done(3) {
            45
        } else {
            75
        }
    }
    // Divide actual work, conserving the full factory rate across integer shares.
    pub fn rates(&self) -> [i64; 5] {
        let mut total = if self.navy.batch.is_some() { 3 } else { 0 };
        let cumulative = self
            .weights
            .iter()
            .enumerate()
            .map(|(i, &weight)| {
                if self.work[i].is_some() {
                    total += weight
                }
                total
            })
            .collect::<Vec<_>>();
        let mut prev = if self.navy.batch.is_some() {
            3 * self.capacity() / total
        } else {
            0
        };
        std::array::from_fn(|i| {
            let next = cumulative[i] * self.capacity() / total.max(1);
            let rate = next - prev;
            prev = next;
            rate
        })
    }
    pub fn research_rate(&self, i: usize) -> i64 {
        self.labs[i] * 5
    }
    pub fn until_event(&self, now: i64, rates: [i64; 5]) -> i64 {
        let mut dt = self.navy.next(now);
        if let Some(b) = self.navy.batch {
            let rate = self.capacity() - rates.iter().sum::<i64>();
            if rate > 0 {
                dt = dt.min((b.left + rate - 1) / rate)
            }
        }
        for (i, rate) in rates.into_iter().enumerate() {
            if rate > 0 {
                let remaining = BUILD[i].2 * DAY - self.work[i].unwrap();
                dt = dt.min((remaining + rate - 1) / rate);
            }
        }
        for (i, t) in TECH.iter().enumerate() {
            let rate = self.research_rate(i);
            if rate > 0 {
                dt = dt.min((t.2 * DAY - self.research[i] + rate - 1) / rate);
            }
        }
        if self.yard > 0 {
            dt = dt.min(self.yard);
        }
        if let Some(t) = self.delivery {
            dt = dt.min(t - now);
        }
        for t in self.registry.fleet.iter().filter_map(|v| v.due) {
            dt = dt.min(t - now);
        }
        dt
    }
}
impl World {
    pub fn available(&self) -> i64 {
        240 + (self.alloy() - 400).max(0) - self.industry.spent
    }
    pub fn shortage(&self, alloy: i64, metal: i64) -> Option<String> {
        if self.available() < alloy {
            Some(format!("Need {} t more alloy", alloy - self.available()))
        } else if self.industry.metal < metal * DAY {
            Some(format!(
                "Need {} t more drive metal",
                metal - self.industry.metal / DAY
            ))
        } else {
            None
        }
    }
    pub(crate) fn policy(&mut self, action: Policy) -> bool {
        let e = &self.industry;
        match action {
            Policy::Navy(c) => return self.command(c),
            Policy::Build(i) if i < BUILD.len() && e.work[i].is_none() => {
                let (name, _, _, a, m) = BUILD[i];
                if self.shortage(a, m).is_some() {
                    return false;
                }
                let e = &mut self.industry;
                e.spent += a;
                e.metal -= m * DAY;
                e.work[i] = Some(0);
                e.weights[i] = e.weights[i].max(1);
                self.note(format!("Construction started: {name}"));
            }
            Policy::Cancel(i) if i < BUILD.len() && e.work[i].is_some() => {
                let e = &mut self.industry;
                e.work[i] = None;
                e.spent -= BUILD[i].3;
                e.metal += BUILD[i].4 * DAY;
                self.note(format!("Cancelled: {}", BUILD[i].0));
            }
            Policy::Weight(i, d) if i < BUILD.len() && d.unsigned_abs() == 1 => {
                let n = e.weights[i] + i64::from(d);
                if !(0..=10).contains(&n) {
                    return false;
                }
                self.industry.weights[i] = n;
            }
            Policy::Labs(i, d) if i < TECH.len() && !e.done(i) && d.unsigned_abs() == 1 => {
                if (d > 0 && e.free_labs() == 0) || (d < 0 && e.labs[i] == 0) {
                    return false;
                }
                self.industry.labs[i] += i64::from(d);
            }
            Policy::Hull if self.launched && e.yard == 0 => {
                let m = e.hull_metal();
                if self.shortage(200, m).is_some() {
                    return false;
                }
                self.industry.spent += 200;
                self.industry.metal -= m * DAY;
                self.industry.yard = HULL_TIME;
                self.note("Shuttle construction started");
            }
            Policy::Link
                if self.surveyed && self.launched && e.delivery.is_none() && e.lumen > 0 =>
            {
                self.industry.convoy = 1 + self.industry.extra;
                self.industry.delivery = Some(self.now + RETURN);
                self.note("Lumen ore service opened");
            }
            _ => return self.design_order(action),
        }
        true
    }
    pub(crate) fn produce(&mut self, dt: i64, rates: [i64; 5]) {
        let e = &mut self.industry;
        let fabrication = e.capacity() - rates.iter().sum::<i64>();
        if let Some(mut b) = e.navy.batch {
            b.left -= fabrication * dt;
            if b.left <= 0 {
                e.navy.batch = None;
                if let Some(entry) = e.navy.stock.iter_mut().find(|(q, _)| *q == b.part) {
                    entry.1 += b.count
                } else {
                    e.navy.stock.push((b.part, b.count))
                }
                self.log.push((
                    self.now,
                    format!("{} x{} placed in stores", b.part.label(), b.count),
                ))
            } else {
                e.navy.batch = Some(b)
            }
        }
        e.metal += 2 * e.built[0] * dt;
        e.fuel_fraction += 2 * e.built[4] * dt;
        self.depot_fuel += e.fuel_fraction / DAY;
        e.fuel_fraction %= DAY;
        self.depot_prop += 175 * e.built[4] * dt;
        for (i, rate) in rates.iter().enumerate() {
            if let Some(work) = &mut e.work[i] {
                *work += rate * dt;
            }
        }
        for i in 0..TECH.len() {
            e.research[i] += e.research_rate(i) * dt;
        }
        if e.yard > 0 {
            e.yard -= dt;
            if e.yard == 0 {
                if let Some(class) = e.registry.building.take() {
                    e.registry.fleet.push(crate::Vessel {
                        class,
                        due: None,
                        repeat: false,
                        delivered: 0,
                    });
                    self.log.push((
                        self.now,
                        format!(
                            "Kestrel {} commissioned as ship {} at Haven",
                            class + 1,
                            e.registry.fleet.len()
                        ),
                    ));
                } else {
                    e.extra += 1;
                    self.log.push((self.now, "New shuttle commissioned".into()));
                }
            }
        }
        for (i, t) in BUILD.iter().enumerate() {
            if e.work[i].is_some_and(|p| p >= t.2 * DAY) {
                e.work[i] = None;
                e.built[i] += 1;
                self.log.push((self.now, format!("{} online", t.0)));
            }
        }
        for (i, t) in TECH.iter().enumerate() {
            if e.labs[i] > 0 && e.done(i) {
                e.labs[i] = 0;
                e.research[i] = t.2 * DAY;
                self.log
                    .push((self.now, format!("Research complete: {}", t.0)));
            }
        }
        if e.delivery == Some(self.now) {
            let tons = (e.convoy * 165).min(e.lumen);
            e.lumen -= tons;
            self.received += tons * DAY;
            e.convoy = e.extra + 1;
            e.delivery = (e.lumen > 0).then_some(self.now + RETURN);
            self.log
                .push((self.now, format!("Lumen delivered {tons} t ore")));
        }
        self.custom_arrivals();
        self.naval_tick(dt);
    }
}
