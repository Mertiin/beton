//! Modular designs and fleet operations. All rates use campaign seconds.
use crate::{World, DAY};
use serde::{Deserialize, Serialize};
mod workshop;
pub use workshop::*;
mod operations;
pub use operations::*;

pub const SYSTEMS: usize = 21;
pub const MODULES: [(&str, &str, i64, i64, i64); SYSTEMS] = [
    ("Engine", "drive power", 35, 9, 4),
    ("Fuel tank", "propellant", 12, 4, 0),
    ("Cargo hold", "tonnes", 18, 6, 0),
    ("Shuttle bay", "handling", 18, 5, 1),
    ("Engineering", "repair teams", 16, 5, 1),
    ("Supply bay", "spares", 10, 3, 0),
    ("Geological", "survey", 20, 5, 3),
    ("Thermal", "passive range", 9, 3, 1),
    ("Active radar", "track range", 16, 5, 2),
    ("Fire control", "control range", 9, 3, 2),
    ("Reactor", "power", 18, 6, 2),
    ("Laser", "beam damage", 16, 6, 2),
    ("Launcher", "salvo", 16, 5, 2),
    ("Magazine", "missiles", 11, 4, 0),
    ("Shield", "absorption", 20, 6, 2),
    ("Fuel hose", "transfer rate", 10, 4, 1),
    ("Jump drive", "transit mass", 36, 10, 5),
    ("Hangar", "strike craft", 42, 12, 4),
    ("Point defence", "intercepts", 10, 4, 1),
    ("Mining rig", "ore yield", 32, 7, 2),
    ("Salvage arm", "recovery", 22, 6, 2),
];
pub const HULLS: [&str; 7] = [
    "Merchant",
    "Prospector",
    "Sentinel",
    "Arsenal",
    "Tender",
    "Carrier",
    "Pathfinder",
];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mount {
    #[serde(default)]
    pub tune: Option<Tune>,
    pub size: i64,
    pub rating: i64,
    pub count: i64,
}
impl Default for Mount {
    fn default() -> Self {
        Self {
            tune: None,
            size: 1,
            rating: 1,
            count: 0,
        }
    }
}
impl Mount {
    pub fn unit(self, i: usize) -> i64 {
        let base = self.size
            * (self.rating + 1)
            * [
                120, 300, 50, 1, 1, 10, 2, 12, 10, 9, 5, 3, 1, 5, 4, 50, 500, 1, 1, 15, 10,
            ][i];
        self.tuned_output(i, base)
    }
    pub fn output(self, i: usize) -> i64 {
        self.count * self.unit(i)
    }
    pub fn mass(self, i: usize) -> i64 {
        {
            let raw = self.size * MODULES[i].2 + self.extra_mass(i);
            if !matches!(i, 0 | 7 | 8 | 9 | 11 | 12) {
                raw - (self.tune.unwrap_or_default().b as i64 - 1) * self.size
            } else {
                raw
            }
        }
    }
    pub fn alloy(self, i: usize) -> i64 {
        self.size * (MODULES[i].3 + self.rating) + self.extra_mass(i) / 4
    }
    pub fn metal(self, i: usize) -> i64 {
        self.size * (MODULES[i].4 + self.rating * self.rating / 3)
            + self.tune.map_or(0, |t| i64::from(t.a + t.b - 2))
    }
    pub fn project(self, i: usize) -> Project {
        Project {
            kind: i,
            tune: self.tune,
            size: self.size,
            rating: self.rating,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    #[serde(default)]
    pub tune: Option<Tune>,
    pub kind: usize,
    pub size: i64,
    pub rating: i64,
}
impl Project {
    pub fn points(self) -> i64 {
        10 * self.size * self.rating
            + MODULES.get(self.kind).map_or(20, |v| v.4 * 5)
            + self.tune.map_or(0, |t| 5 * i64::from(t.a + t.b))
    }
    pub fn label(self) -> String {
        if let Some(t) = self.tune {
            return t.name();
        }
        format!("{} {}-{}", MODULES[self.kind].0, self.size, self.rating)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Round {
    pub payload: i64,
    pub motor: i64,
    pub endurance: i64,
    pub guidance: i64,
}
impl Default for Round {
    fn default() -> Self {
        Self {
            payload: 2,
            motor: 1,
            endurance: 2,
            guidance: 1,
        }
    }
}
impl Round {
    pub fn size(self) -> i64 {
        self.payload + self.motor + self.endurance + self.guidance
    }
    pub fn damage(self) -> i64 {
        self.payload * 2
    }
    pub fn range(self) -> i64 {
        60 * self.endurance * self.motor / self.size()
    }
    pub fn speed(self) -> i64 {
        36000 * self.motor / self.size()
    }
    pub fn valid(self) -> bool {
        [self.payload, self.motor, self.endurance, self.guidance]
            .iter()
            .all(|v| (1..=6).contains(v))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    #[serde(default)]
    pub munition: Option<Project>,
    #[serde(default)]
    pub round: Round,
    #[serde(default)]
    pub tag: [u8; 12],
    pub name: usize,
    pub fit: [Mount; SYSTEMS],
    pub layers: i64,
    pub months: i64,
}
impl Plan {
    pub fn preset(name: usize) -> Self {
        let mut p = Self {
            tag: [0; 12],
            munition: None,
            round: Round::default(),
            name,
            fit: [Mount::default(); SYSTEMS],
            layers: if name == 3 { 2 } else { 1 },
            months: 2,
        };
        let ids: &[usize] = match name {
            0 => &[0, 0, 1, 2, 2, 3, 4],
            1 => &[0, 0, 1, 2, 4, 6, 19],
            2 => &[0, 0, 1, 4, 7, 8, 9, 10, 11, 14, 18],
            3 => &[0, 0, 1, 4, 7, 8, 9, 12, 13, 13, 18],
            4 => &[0, 0, 1, 1, 1, 3, 4, 5, 15, 16],
            5 => &[0, 0, 1, 4, 8, 9, 13, 17, 18],
            _ => &[0, 0, 1, 4, 6, 7, 16, 20],
        };
        for &i in ids {
            p.fit[i].count += 1
        }
        p
    }
    pub fn valid(&self) -> bool {
        self.round.valid()
            && self
                .tag
                .iter()
                .all(|v| *v == 0 || v.is_ascii_alphanumeric())
            && self.name < HULLS.len()
            && (0..=12).contains(&self.layers)
            && (1..=36).contains(&self.months)
            && self.fit.iter().all(|m| {
                (0..=16).contains(&m.count)
                    && (1..=8).contains(&m.size)
                    && (1..=5).contains(&m.rating)
            })
    }
    pub fn stats(&self, compact: bool) -> Rating {
        let mut a = Rating {
            mass: 65,
            alloy: 18,
            metal: 2,
            crew: 6,
            ..Default::default()
        };
        for (i, &m) in self.fit.iter().enumerate() {
            if m.count == 0 {
                continue;
            }
            a.out[i] = m.output(i);
            a.crew += m.count * (1 + m.mass(i) / 12);
            a.mass += m.count * m.mass(i);
            a.alloy += m.count * m.alloy(i);
            let metal = m.count * m.metal(i);
            a.metal += if i == 0 && compact {
                (metal * 3 + 4) / 5
            } else {
                metal
            };
            if matches!(i, 8..=14 | 17 | 18) || (i == 0 && m.rating >= 4) {
                a.naval = true
            }
        }
        if a.out[13] > 0 {
            a.out[13] = a.out[13] * 6 / self.round.size();
            a.metal += (self.round.guidance - 1) * self.fit[13].count;
        }
        let o = a.out;
        a.quarters = (a.crew * (self.months + 3) + 9) / 10;
        a.mass += a.quarters + o[2];
        a.armour = (a.mass + 49) / 50 * self.layers;
        a.mass += a.armour;
        a.alloy += (a.armour + a.quarters + 3) / 4;
        a.time = (a.alloy + a.mass / 10) * DAY / 24;
        a.speed = 1000 * o[0] / a.mass;
        let m = self.fit[0];
        a.burn = m.count * m.burn();
        a.range = o[1] * a.speed * DAY / a.burn.max(1) / 1_000_000;
        a.spares = 8 + o[4] * 4 + o[5];
        a.oversize = o[12] > 0 && self.round.size() > self.fit[12].capacity();
        a.power = self.fit[11].count * self.fit[11].draw() + o[14] / 2;
        a.signature = a.burn + a.power + o[8];
        a
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Rating {
    pub oversize: bool,
    pub out: [i64; SYSTEMS],
    pub mass: i64,
    pub quarters: i64,
    pub crew: i64,
    pub armour: i64,
    pub speed: i64,
    pub burn: i64,
    pub range: i64,
    pub spares: i64,
    pub signature: i64,
    pub power: i64,
    pub alloy: i64,
    pub metal: i64,
    pub time: i64,
    pub naval: bool,
}
impl Rating {
    pub fn issue(self) -> Option<&'static str> {
        let o = self.out;
        if self.oversize {
            Some("Increase launcher size for this round")
        } else if self.speed == 0 {
            Some("Install an engine")
        } else if o[1] == 0 {
            Some("Install fuel tanks")
        } else if self.power > o[10] {
            Some("Add reactor capacity for beams and shields")
        } else if (o[11] + o[12] + o[17]) > 0 && o[9] == 0 {
            Some("Weapons need fire control")
        } else if o[12] + o[17] > 0 && o[13] == 0 {
            Some("Launchers and craft require a magazine")
        } else if o[19] > 0 && o[2] == 0 {
            Some("Mining needs a cargo hold")
        } else {
            None
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Task {
    Tool(usize),
    Build(usize),
    Refit(usize, usize),
    Overhaul(usize),
    Replenish(usize),
    Expand,
    Slip,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    Register(Plan),
    Create(Project),
    Fabricate(Project, i64),
    Doctrine(usize, usize),
    Research(Project),
    Labs(i8),
    Yard(usize, Task),
    Group(usize, usize),
    Sail(usize, Mission),
    Queue(usize, Mission),
    Clear(usize),
    Pace(usize, i8),
    Reserve(usize, i8),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Job {
    pub task: Task,
    pub alloy: i64,
    pub metal: i64,
    pub duration: i64,
    pub due: i64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dock {
    pub capacity: i64,
    pub slips: usize,
    pub tool: Option<usize>,
    pub jobs: Vec<Job>,
}
impl Default for Dock {
    fn default() -> Self {
        Self {
            capacity: 1200,
            slips: 1,
            tool: None,
            jobs: vec![],
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Navy {
    pub catalog: Vec<Project>,
    pub stock: Vec<(Project, i64)>,
    pub batch: Option<Batch>,
    pub plans: Vec<Plan>,
    pub certified: Vec<Project>,
    pub project: Option<Project>,
    pub labs: i64,
    pub progress: i64,
    pub docks: [Dock; 2],
    pub ships: Vec<Ship>,
    pub groups: [Group; 5],
    pub surveyed: [bool; 3],
    pub salvage: i64,
    pub victories: i64,
    pub reserves: [i64; 2],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch {
    pub part: Project,
    pub count: i64,
    pub left: i64,
}
impl Navy {
    pub fn inventory(&self, p: Project) -> i64 {
        self.stock
            .iter()
            .find(|(q, _)| *q == p)
            .map_or(0, |(_, n)| *n)
    }
    pub fn fitted_stock(&self, p: &Plan) -> Vec<(Project, i64)> {
        p.fit
            .iter()
            .enumerate()
            .filter_map(|(i, m)| {
                let q = m.project(i);
                let units = self.inventory(q).min(m.count);
                (units > 0).then_some((q, units))
            })
            .collect()
    }

    pub fn task_name(&self, t: Task) -> String {
        match t {
            Task::Tool(i) => format!("Tool for {}", self.name(i)),
            Task::Build(i) => format!("Build {}", self.name(i)),
            Task::Replenish(i) => format!("Resupply hull {}", i + 1),
            Task::Overhaul(i) => format!("Overhaul hull {}", i + 1),
            Task::Refit(i, k) => format!("Refit {} to {}", i + 1, self.name(k)),
            Task::Expand => "Expand 500 t".into(),
            Task::Slip => "Add slipway".into(),
        }
    }
    pub fn name(&self, id: usize) -> String {
        let p = self.plans[id];
        let tag = std::str::from_utf8(&p.tag).unwrap().trim_matches('\0');
        format!(
            "{} {:02}",
            if tag.is_empty() { HULLS[p.name] } else { tag },
            id + 1
        )
    }
    pub fn approved(&self, p: Project) -> bool {
        (p.tune.is_none() && p.rating <= 2 && p.size <= 2) || self.certified.contains(&p)
    }
    pub fn missing(&self, p: &Plan) -> Option<Project> {
        p.fit
            .iter()
            .enumerate()
            .filter(|(_, m)| m.count > 0)
            .map(|(i, m)| m.project(i))
            .chain(p.munition)
            .find(|&q| !self.approved(q))
    }
    pub fn busy(&self, i: usize) -> bool {
        self.docks
            .iter()
            .flat_map(|d| &d.jobs)
            .any(|j| matches!(j.task,Task::Overhaul(k)|Task::Replenish(k)|Task::Refit(k,_) if i==k))
    }
    pub fn compatible(&self, tool: usize, id: usize) -> bool {
        let a = self.plans[tool];
        let b = self.plans[id];
        let cost = a.stats(false).alloy;
        let (delta, _) = Self::changes(a, b);
        delta * 5 <= cost && a.stats(false).naval == b.stats(false).naval
    }
    fn changes(a: Plan, b: Plan) -> (i64, i64) {
        let mut alloy = 0;
        let mut metal = 0;
        for i in 0..SYSTEMS {
            let x = a.fit[i];
            let y = b.fit[i];
            let keep = if x.project(i) == y.project(i) {
                x.count.min(y.count)
            } else {
                0
            };
            alloy += (y.count - keep) * y.alloy(i) + (x.count - keep) * x.alloy(i) / 4;
            metal += (y.count - keep) * y.metal(i);
        }
        let x = a.stats(false);
        let y = b.stats(false);
        alloy += ((x.armour - y.armour).abs() + (x.quarters - y.quarters).abs() + 3) / 4;
        (alloy.max(1), metal)
    }
    pub fn next(&self, now: i64) -> i64 {
        let mut dt = i64::MAX;
        if let Some(p) = self.project.filter(|_| self.labs > 0) {
            let rate = self.labs * 5;
            dt = (p.points() * DAY - self.progress + rate - 1) / rate
        }
        for j in self.docks.iter().flat_map(|d| &d.jobs) {
            dt = dt.min(j.due - now)
        }
        for t in self.groups.iter().filter_map(|g| g.due) {
            dt = dt.min(t - now)
        }
        dt
    }
}
impl World {
    pub fn batch_cost(&self, p: Project, count: i64) -> Option<(i64, i64, i64)> {
        if p.kind >= SYSTEMS
            || !(1..=8).contains(&p.size)
            || !(1..=5).contains(&p.rating)
            || !(1..=16).contains(&count)
            || !self.industry.navy.approved(p)
        {
            return None;
        }
        let m = Mount {
            tune: p.tune,
            size: p.size,
            rating: p.rating,
            count,
        };
        let a = m.alloy(p.kind) * count;
        let metal = m.metal(p.kind) * count;
        Some((
            a,
            if p.kind == 0 && self.industry.done(3) {
                (metal * 3 + 4) / 5
            } else {
                metal
            },
            (a + metal) * 4 * DAY,
        ))
    }
    pub fn quote(&self, y: usize, task: Task) -> Result<Job, &'static str> {
        let n = &self.industry.navy;
        let d = n.docks.get(y).ok_or("Unknown yard")?;
        if d.jobs.len() >= d.slips
            || d.jobs
                .iter()
                .any(|j| matches!(j.task, Task::Expand | Task::Slip | Task::Tool(_)))
        {
            return Err("Yard busy");
        }
        if !d.jobs.is_empty() && matches!(task, Task::Expand | Task::Slip | Task::Tool(_)) {
            return Err("Wait for idle yard");
        }
        if let Task::Overhaul(i) | Task::Replenish(i) | Task::Refit(i, _) = task {
            let v = n.ships.get(i).ok_or("Select a ship")?;
            if n.busy(i) || n.groups[v.group].due.is_some() {
                return Err("Ship unavailable");
            }
            if n.plans[v.class].stats(false).naval as usize != y {
                return Err("Wrong yard for vessel");
            }
        }
        let (a, m, t) = match task {
            Task::Expand => (60, 8, 5 * DAY),
            Task::Slip if d.slips < 3 => (80, 12, 7 * DAY),
            Task::Slip => return Err("Maximum slipways"),
            Task::Replenish(i) => {
                let v = &n.ships[i];
                let a = n.plans[v.class].stats(false);
                let sp = a.spares - v.spares;
                let ammo = a.out[13] - v.ammo;
                if sp + ammo == 0 {
                    return Err("Stores full");
                }
                (
                    (sp + 3) / 4 + (ammo + 4) / 5,
                    (ammo + 9) / 10,
                    3600 + (sp + ammo) * 600,
                )
            }
            Task::Overhaul(i) => {
                let v = &n.ships[i];
                (
                    5 + v.damage + v.wear / 4,
                    2 + v.damage / 5,
                    DAY + v.damage * 3600,
                )
            }
            Task::Tool(id) | Task::Build(id) | Task::Refit(_, id) => {
                let p = *n.plans.get(id).ok_or("Register a class first")?;
                let s = p.stats(self.industry.done(3));
                if s.naval as usize != y {
                    return Err("Wrong yard type");
                }
                if s.mass > d.capacity {
                    return Err("Expand yard capacity");
                }
                if n.missing(&p).is_some() {
                    return Err("Research prototype first");
                }
                if matches!(task, Task::Tool(_)) {
                    if d.tool.is_some_and(|k| n.compatible(k, id)) {
                        return Err("Already compatible");
                    }
                    (s.alloy / 10, 0, s.time / 4)
                } else {
                    if !d.tool.is_some_and(|k| n.compatible(k, id)) {
                        return Err("Retool this yard first");
                    }
                    if let Task::Refit(i, _) = task {
                        let v = &n.ships[i];
                        if v.class == id {
                            return Err("Already fitted");
                        }
                        let (a, m) = Navy::changes(n.plans[v.class], p);
                        (a + 5, m, (a + 5) * DAY / 24)
                    } else {
                        let mut a = s.alloy;
                        let mut m = s.metal;
                        for (q, k) in n.fitted_stock(&p) {
                            let (da, dm, _) = self.batch_cost(q, k).unwrap();
                            a -= da;
                            m -= dm
                        }
                        (a, m, s.time - (s.alloy - a) * DAY / 24)
                    }
                }
            }
        };
        Ok(Job {
            task,
            alloy: a,
            metal: m,
            duration: t,
            due: self.now + t,
        })
    }
    pub(crate) fn command(&mut self, c: Command) -> bool {
        let e = &self.industry;
        let n = &e.navy;
        match c {
            Command::Create(p)
                if p.custom_valid() && !n.catalog.iter().any(|q| q.label() == p.label()) =>
            {
                self.industry.navy.catalog.push(p);
                self.note(format!("{} added to Parts", p.label()));
            }
            Command::Register(mut p)
                if p.valid() && n.known(&p) && p.stats(false).issue().is_none() =>
            {
                for m in &mut p.fit {
                    if m.count == 0 {
                        *m = Mount::default()
                    }
                }
                if n.plans.contains(&p) {
                    return false;
                }
                let id = n.plans.len();
                self.industry.navy.plans.push(p);
                self.note(format!("Registered {}", self.industry.navy.name(id)));
            }
            Command::Research(p)
                if (n.catalog.contains(&p)
                    || p.tune.is_none()
                        && p.kind < SYSTEMS
                        && (1..=8).contains(&p.size)
                        && (1..=5).contains(&p.rating))
                    && !n.approved(p)
                    && n.project.is_none()
                    && e.free_labs() > 0 =>
            {
                let labs = e.free_labs();
                let n = &mut self.industry.navy;
                n.labs = labs;
                n.project = Some(p);
                self.note(format!("Developing {}", p.label()));
            }
            Command::Labs(d)
                if d.unsigned_abs() == 1
                    && n.project.is_some()
                    && (d < 0 && n.labs > 0 || d > 0 && e.free_labs() > 0) =>
            {
                self.industry.navy.labs += d as i64
            }
            Command::Fabricate(p, count) if n.batch.is_none() => {
                let Some((a, m, left)) = self.batch_cost(p, count) else {
                    return false;
                };
                if self.shortage(a, m).is_some() {
                    return false;
                }
                let e = &mut self.industry;
                e.spent += a;
                e.metal -= m * DAY;
                e.navy.batch = Some(Batch {
                    part: p,
                    count,
                    left,
                });
                self.note(format!("Factories started {} x{count}", p.label()));
            }
            Command::Yard(y, task) => {
                let Ok(j) = self.quote(y, task) else {
                    return false;
                };
                if self.shortage(j.alloy, j.metal).is_some() {
                    return false;
                }
                let e = &mut self.industry;
                e.spent += j.alloy;
                e.metal -= j.metal * DAY;
                if let Task::Build(id) = task {
                    for (q, count) in e.navy.fitted_stock(&e.navy.plans[id]) {
                        let entry = e.navy.stock.iter_mut().find(|(p, _)| *p == q).unwrap();
                        entry.1 -= count
                    }
                }
                e.navy.docks[y].jobs.push(j);
                self.note(format!(
                    "{} yard started {}",
                    if y == 0 { "Civil" } else { "Naval" },
                    self.industry.navy.task_name(task)
                ));
            }
            _ => return self.fleet_command(c),
        }
        true
    }
    pub(crate) fn naval_tick(&mut self, dt: i64) {
        let n = &mut self.industry.navy;
        if let Some(p) = n.project {
            n.progress += n.labs * 5 * dt;
            if n.progress >= p.points() * DAY {
                n.certified.push(p);
                n.project = None;
                n.labs = 0;
                n.progress = 0;
                self.log
                    .push((self.now, format!("{} certified for production", p.label())))
            }
        }
        for y in 0..2 {
            while let Some(k) = n.docks[y].jobs.iter().position(|j| j.due == self.now) {
                let job = n.docks[y].jobs.remove(k);
                let msg = match job.task {
                    Task::Tool(id) => {
                        n.docks[y].tool = Some(id);
                        format!("Tooled for {}", n.name(id))
                    }
                    Task::Expand => {
                        n.docks[y].capacity += 500;
                        "Yard capacity increased".into()
                    }
                    Task::Slip => {
                        n.docks[y].slips += 1;
                        "Slipway added".into()
                    }
                    Task::Build(id) => {
                        let group = (0..4)
                            .find(|&g| {
                                n.groups[g].due.is_none() && !n.ships.iter().any(|v| v.group == g)
                            })
                            .or_else(|| (0..4).find(|&g| n.groups[g].due.is_none()))
                            .unwrap_or(4);
                        let v = Ship::new(id, group, &n.plans[id]);
                        n.ships.push(v);
                        format!("{} commissioned as hull {}", n.name(id), n.ships.len())
                    }
                    Task::Refit(i, id) => {
                        let v = &mut n.ships[i];
                        let a = n.plans[id].stats(false);
                        if n.plans[v.class].round != n.plans[id].round {
                            v.ammo = 0
                        }
                        v.class = id;
                        v.ammo = v.ammo.min(a.out[13]);
                        v.spares = v.spares.min(a.spares);
                        format!("Hull {} refitted", i + 1)
                    }
                    Task::Replenish(i) => {
                        let v = &mut n.ships[i];
                        let a = n.plans[v.class].stats(false);
                        v.spares = a.spares;
                        v.ammo = a.out[13];
                        format!("Hull {} replenished", i + 1)
                    }
                    Task::Overhaul(i) => {
                        let v = &mut n.ships[i];
                        let (g, id, tons) = (v.group, v.class, v.tons);
                        *v = Ship::new(id, g, &n.plans[id]);
                        v.tons = tons;
                        format!("Hull {} overhauled", i + 1)
                    }
                };
                self.log.push((self.now, msg))
            }
        }
        self.fleet_tick();
    }
}
