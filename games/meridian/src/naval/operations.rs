use super::*;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mission {
    #[default]
    Freight,
    Survey,
    Mine,
    Patrol,
    Salvage,
    Jump,
    Cinder,
    Ilex,
}
pub const MISSIONS: [Mission; 8] = [
    Mission::Freight,
    Mission::Survey,
    Mission::Mine,
    Mission::Patrol,
    Mission::Salvage,
    Mission::Jump,
    Mission::Cinder,
    Mission::Ilex,
];
impl Mission {
    pub fn target(self) -> usize {
        match self {
            Self::Freight => 2,
            Self::Cinder => 1,
            Self::Jump | Self::Ilex => 5,
            _ => 4,
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Freight => "Lumen freight",
            Self::Survey => "Survey Vesper",
            Self::Mine => "Mine Vesper",
            Self::Patrol => "Intercept raiders",
            Self::Salvage => "Recover wrecks",
            Self::Ilex => "Mine Ilex",
            Self::Jump => "Ilex jump survey",
            Self::Cinder => "Supply Cinder",
        }
    }
    fn distance(self) -> i64 {
        (match self {
            Self::Freight => 432,
            Self::Cinder => 1296,
            Self::Jump | Self::Ilex => 280,
            _ => 560,
        }) * 1_000_000
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ship {
    pub class: usize,
    pub group: usize,
    pub wear: i64,
    pub damage: i64,
    pub ammo: i64,
    pub spares: i64,
    pub tons: i64,
    pub cargo: i64,
    pub fuel: i64,
    pub disabled: Option<usize>,
    pub ready: [usize; 2],
}
impl Ship {
    pub fn new(class: usize, group: usize, p: &Plan) -> Self {
        let a = p.stats(false);
        Self {
            class,
            group,
            wear: 0,
            damage: 0,
            ammo: a.out[13],
            spares: a.spares,
            tons: 0,
            cargo: 0,
            fuel: 0,
            disabled: None,
            ready: [0; 2],
        }
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Home,
    Outbound,
    Working,
    Returning,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub pace: i64,
    pub reserve: i64,
    pub queue: Vec<Mission>,
    pub phase: Phase,
    pub due: Option<i64>,
    pub start: i64,
    pub mission: Mission,
    pub route: Route,
    pub report: String,
    pub doctrine: usize,
    pub contact: Option<Contact>,
}
impl Default for Group {
    fn default() -> Self {
        Self {
            pace: 100,
            reserve: 10,
            queue: vec![],
            phase: Phase::Home,
            due: None,
            start: 0,
            mission: Mission::Freight,
            route: Route::default(),
            report: String::new(),
            doctrine: 0,
            contact: None,
        }
    }
}
impl Group {
    pub fn progress(&self, now: i64) -> f32 {
        let Some(t) = self.due else { return 0. };
        let p = (now - self.start) as f32 / (t - self.start) as f32;
        match self.phase {
            Phase::Outbound => p,
            Phase::Returning => 1. - p,
            Phase::Working => 1.,
            _ => 0.,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Route {
    pub speed: i64,
    pub fuel: i64,
    pub travel: i64,
    pub work: i64,
    pub cargo: i64,
    pub heat: i64,
    pub transfer: i64,
    pub supplies: i64,
    pub load: i64,
}
impl Route {
    pub fn duration(self) -> i64 {
        self.travel * 2 + self.work
    }
    fn burn(self, a: Rating) -> i64 {
        let rate = (a.burn * self.speed * self.speed + a.speed * a.speed - 1) / (a.speed * a.speed);
        (rate * 2 * self.travel + DAY - 1) / DAY
    }
    fn upkeep(self, a: Rating) -> i64 {
        (self.duration() + DAY * (2 + a.out[4]) - 1) / (DAY * (2 + a.out[4]))
    }
}
impl World {
    pub fn forecast(&self, g: usize, m: Mission) -> Result<Route, &'static str> {
        let n = &self.industry.navy;
        if g >= 4 {
            return Err("Select a task group");
        }
        let group = &n.groups[g];
        if group.due.is_some() {
            return Err("Group deployed");
        }
        let mut r = Route {
            speed: i64::MAX,
            ..Default::default()
        };
        let mut total = [0; SYSTEMS];
        let mut mass = 0;
        let mut months = 36;
        let mut weapons = false;
        for (i, v) in n.ships.iter().enumerate().filter(|(_, v)| v.group == g) {
            if n.busy(i) {
                return Err("Wait for yard work");
            }
            if v.disabled.is_some() || v.wear >= 100 {
                return Err("Overhaul required");
            }
            let p = n.plans[v.class];
            let a = p.stats(false);
            months = months.min(p.months);
            mass += a.mass;
            r.speed = r.speed.min(a.speed);
            weapons |= a.out[11] > 0 || (v.ammo > 0 && a.out[12] + a.out[17] > 0);
            for k in 0..SYSTEMS {
                total[k] += a.out[k]
            }
        }
        if r.speed == i64::MAX {
            return Err("Assign a ship first");
        }
        r.speed = (r.speed * group.pace / 100).max(1);
        r.travel = (m.distance() + r.speed - 1) / r.speed;
        r.cargo = total[2];
        r.work = match m {
            Mission::Freight if !self.surveyed => return Err("Survey Lumen with S"),
            Mission::Freight if self.industry.lumen == 0 => return Err("Lumen exhausted"),
            Mission::Cinder if self.depot_fuel == 0 => return Err("No camp fuel"),
            Mission::Freight | Mission::Cinder if r.cargo == 0 => return Err("Needs cargo holds"),
            Mission::Freight | Mission::Cinder => DAY * 2 / (1 + total[3]),
            Mission::Survey if n.surveyed[0] => return Err("Vesper surveyed"),
            Mission::Jump if n.surveyed[1] => return Err("Ilex surveyed"),
            Mission::Ilex if !n.surveyed[1] => return Err("Survey Ilex first"),
            Mission::Ilex if n.reserves[1] == 0 => return Err("Ilex depleted"),
            Mission::Jump | Mission::Ilex if total[16] < mass => {
                return Err("Insufficient jump capacity")
            }
            Mission::Survey | Mission::Jump if total[6] == 0 => {
                return Err("Needs geological sensors")
            }
            Mission::Survey | Mission::Jump => DAY * 12 / total[6],
            Mission::Mine if !n.surveyed[0] => return Err("Survey Vesper first"),
            Mission::Mine if n.reserves[0] == 0 => return Err("Deposit depleted"),
            Mission::Mine | Mission::Ilex if total[19] == 0 || r.cargo == 0 => {
                return Err("Needs mining rig and hold")
            }
            Mission::Mine | Mission::Ilex => DAY * r.cargo / total[19],
            Mission::Patrol if !weapons => return Err("Needs armed ships or ammo"),
            Mission::Patrol if total[8] == 0 => return Err("Needs active radar"),
            Mission::Patrol => DAY,
            Mission::Salvage if n.salvage == 0 => return Err("No wrecks at Vesper"),
            Mission::Salvage if total[20] == 0 => return Err("Needs salvage arm"),
            Mission::Salvage => DAY * 40 / total[20],
        };
        let mut spare = 0;
        let mut tender = 0;
        let mut stock = 0;
        for v in n.ships.iter().filter(|v| v.group == g) {
            let a = n.plans[v.class].stats(false);
            let burn = r.burn(a);
            r.fuel += burn;
            let margin = a.out[1] * (100 - group.reserve) / 100 - burn;
            if margin < 0 {
                r.transfer -= margin
            } else if a.out[15] > 0 {
                tender += margin
            }
            if (burn + 1) / 2 > a.out[1] * (100 - group.reserve) / 100 {
                return Err("Tank too small for one leg");
            }
            r.heat += a.signature * r.speed / a.speed;
        }
        if r.transfer > tender {
            return Err("Range short. Slow down or add tanker");
        }
        if r.transfer > 0 {
            r.work += r.transfer * 3600 / total[15]
        }
        for v in n.ships.iter().filter(|v| v.group == g) {
            let a = n.plans[v.class].stats(false);
            let diff = v.spares - r.upkeep(a);
            if diff < 0 {
                r.supplies -= diff
            } else if a.out[3] > 0 {
                spare += diff
            }
            stock += v.spares;
        }
        if r.supplies > spare || stock == 0 {
            return Err("Resupply or add supply ship");
        }

        if r.duration() > months * 30 * DAY {
            return Err("Crew deployment too short");
        }
        if self.depot_prop < r.fuel * DAY {
            return Err("Haven lacks propellant");
        }
        if m == Mission::Cinder {
            r.load = self.depot_fuel.min(r.cargo).min(40)
        }
        Ok(r)
    }
    pub(super) fn fleet_command(&mut self, c: Command) -> bool {
        if let Command::Sail(g, m) = c {
            let Ok(r) = self.forecast(g, m) else {
                return false;
            };
            self.depot_prop -= r.fuel * DAY;
            self.depot_fuel -= r.load;
            let n = &mut self.industry.navy;
            let group = &mut n.groups[g];
            group.phase = Phase::Outbound;
            group.start = self.now;
            group.due = Some(self.now + r.travel);
            group.mission = m;
            group.route = r;
            group.report = format!("{} underway", m.title());
            let mut need = r.supplies;
            let mut transfer = r.transfer;
            for v in n.ships.iter_mut().filter(|v| v.group == g) {
                let a = n.plans[v.class].stats(false);
                let usable = a.out[1] * (100 - group.reserve) / 100;
                v.ready = [0; 2];
                v.fuel = r.burn(a).min(usable);
                if a.out[15] > 0 {
                    let take = (usable - v.fuel).min(transfer);
                    v.fuel += take;
                    transfer -= take;
                }
                v.spares = (v.spares - r.upkeep(a)).max(0);
                if a.out[3] > 0 {
                    let take = v.spares.min(need);
                    v.spares -= take;
                    need -= take
                }
            }
            self.note(format!("Group {} departed for {}", g + 1, m.title()));
            return true;
        }
        let n = &mut self.industry.navy;
        match c {
            Command::Group(i, g)
                if g < 5
                    && i < n.ships.len()
                    && !n.busy(i)
                    && n.groups[g].due.is_none()
                    && n.groups[n.ships[i].group].due.is_none() =>
            {
                n.ships[i].group = g
            }
            Command::Pace(g, d) if g < 4 && d.unsigned_abs() == 1 && n.groups[g].due.is_none() => {
                n.groups[g].pace = (n.groups[g].pace + 10 * d as i64).clamp(20, 100)
            }
            Command::Reserve(g, d)
                if g < 4 && d.unsigned_abs() == 1 && n.groups[g].due.is_none() =>
            {
                n.groups[g].reserve = (n.groups[g].reserve + 5 * d as i64).clamp(0, 50)
            }
            Command::Queue(g, m)
                if g < 4 && n.groups[g].due.is_some() && n.groups[g].queue.len() < 8 =>
            {
                n.groups[g].queue.push(m)
            }
            Command::Doctrine(g, k) if g < 4 && k < 4 => n.groups[g].doctrine = k,
            Command::Clear(g) if g < 4 => n.groups[g].queue.clear(),
            _ => return false,
        }
        true
    }
    pub(super) fn fleet_tick(&mut self) {
        for g in 0..4 {
            let n = &mut self.industry.navy;
            if n.groups[g].due != Some(self.now) {
                continue;
            }
            let r = n.groups[g].route;
            let m = n.groups[g].mission;
            let mut next = None;
            n.groups[g].start = self.now;
            match n.groups[g].phase {
                Phase::Outbound => {
                    for v in n.ships.iter_mut().filter(|v| v.group == g) {
                        v.fuel = r.burn(n.plans[v.class].stats(false)) / 2
                    }
                    n.groups[g].phase = Phase::Working;
                    if m == Mission::Patrol {
                        n.groups[g].contact = Some(Contact {
                            round: 0,
                            hull: 12 + n.victories.min(8) * 3,
                            damage: 0,
                        });
                        n.groups[g].due = Some(self.now + r.work / 4);
                        n.groups[g].report = "Contact approaching Vesper".into();
                    } else {
                        n.groups[g].due = Some(self.now + r.work);
                    }
                    if m == Mission::Cinder {
                        self.fuel += r.load * DAY
                    }
                }
                Phase::Working => {
                    let msg = match m {
                        Mission::Survey => {
                            if !n.surveyed[0] {
                                n.surveyed[0] = true;
                                n.reserves[0] = 8000;
                            }
                            "Vesper surveyed. 8000 t ore".to_string()
                        }
                        Mission::Jump => {
                            if !n.surveyed[1] {
                                n.surveyed[1] = true;
                                n.reserves[1] = 4000;
                            }
                            "Ilex surveyed. 4000 t ore".to_string()
                        }
                        Mission::Freight | Mission::Mine | Mission::Ilex => {
                            let deposit = if m == Mission::Freight {
                                &mut self.industry.lumen
                            } else {
                                &mut n.reserves[usize::from(m == Mission::Ilex)]
                            };
                            let start = *deposit;
                            for v in n.ships.iter_mut().filter(|v| v.group == g) {
                                v.cargo = n.plans[v.class].stats(false).out[2].min(*deposit);
                                *deposit -= v.cargo
                            }
                            format!("Loaded {} t ore", start - *deposit)
                        }
                        Mission::Cinder => format!("Supplied Cinder with {} t camp fuel", r.load),
                        Mission::Patrol => {
                            let report = n.exchange(g);
                            if n.groups[g].contact.is_some() {
                                n.groups[g].report = report.clone();
                                self.log.push((self.now, report));
                                n.groups[g].due = Some(self.now + r.work / 4);
                                continue;
                            }
                            report
                        }
                        Mission::Salvage => {
                            let take = n.salvage.min(100);
                            n.salvage -= take;
                            n.groups[g].route.load = take;
                            format!("Recovered {take} t metal")
                        }
                    };
                    n.groups[g].report = msg.clone();
                    self.log.push((self.now, msg));
                    n.groups[g].phase = Phase::Returning;
                    n.groups[g].due = Some(self.now + r.travel);
                }
                Phase::Returning => {
                    let mut tons = 0;
                    for v in n.ships.iter_mut().filter(|v| v.group == g) {
                        let a = n.plans[v.class].stats(false);
                        v.wear += (r.duration() / DAY + 1) * (if a.naval { 2 } else { 1 })
                            / (1 + a.out[4] / 2);
                        tons += v.cargo;
                        v.tons += v.cargo;
                        v.cargo = 0;
                        v.fuel = 0;
                    }
                    self.received += tons * DAY;
                    if m == Mission::Salvage {
                        self.industry.metal += r.load * DAY
                    }
                    let f = &mut n.groups[g];
                    f.phase = Phase::Home;
                    f.due = None;
                    self.log.push((
                        self.now,
                        format!("Group {} returned to Haven with {tons} t ore", g + 1),
                    ));
                    if !f.queue.is_empty() {
                        next = Some(f.queue.remove(0))
                    }
                }
                _ => unreachable!(),
            }
            if let Some(task) = next {
                if !self.fleet_command(Command::Sail(g, task)) {
                    self.industry.navy.groups[g].queue.clear();
                    self.note(format!(
                        "Group {} held: {}",
                        g + 1,
                        self.forecast(g, task).unwrap_err()
                    ))
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contact {
    pub round: usize,
    pub hull: i64,
    pub damage: i64,
}
pub const BANDS: [i64; 4] = [30, 18, 9, 4];
pub const DOCTRINES: [&str; 4] = ["Free fire", "Beams only", "Missiles only", "Hold fire"];
impl Navy {
    fn exchange(&mut self, g: usize) -> String {
        let f = &mut self.groups[g];
        let mut c = f.contact.take().unwrap();
        let range = BANDS[c.round];
        let mut thermal = 0;
        let mut radar = 0;
        let mut defence = 0;
        for v in self.ships.iter().filter(|v| v.group == g) {
            let mut o = self.plans[v.class].stats(false).out;
            if let Some(k) = v.disabled {
                o[k] = 0
            }
            radar = radar.max(o[8]);
            thermal = thermal.max(o[7]);
            defence += o[18]
        }
        let mut dealt = 0;
        if c.hull > 0 && radar >= range && f.doctrine != 3 {
            for v in self.ships.iter_mut().filter(|v| v.group == g) {
                let mut o = self.plans[v.class].stats(false).out;
                if let Some(k) = v.disabled {
                    o[k] = 0
                }
                let p = self.plans[v.class];
                let track = p.fit[9].tracking().min(p.fit[8].tracking());
                if o[9] < range || track < 4 + self.victories.min(8) {
                    continue;
                }
                let ord = self.plans[v.class].round;
                let salvo = if f.doctrine != 1 && range <= ord.range() && c.round >= v.ready[0] {
                    (o[12] + o[17]).min(v.ammo)
                } else {
                    0
                };
                if salvo > 0 {
                    v.ready[0] = c.round + p.fit[12].cooldown(12)
                }
                v.ammo -= salvo;
                let tracking = ord.speed() / 1000 + ord.guidance * 2;
                let evasion = 4 + self.victories.min(8);
                let landed = if tracking >= evasion {
                    salvo
                } else {
                    salvo * tracking / evasion
                };
                dealt += landed * ord.damage()
                    + if range <= p.fit[11].reach() && f.doctrine != 2 && c.round >= v.ready[1] {
                        v.ready[1] = c.round + p.fit[11].cooldown(11);
                        o[11]
                    } else {
                        0
                    };
                if dealt >= c.hull {
                    break;
                }
            }
        }
        c.hull = (c.hull - dealt).max(0);
        if c.hull > 0 && (range <= 18 || thermal < range && f.route.heat > 30) {
            let count = self.ships.iter().filter(|v| v.group == g).count();
            let target = self
                .ships
                .iter_mut()
                .filter(|v| v.group == g)
                .nth(c.round % count)
                .unwrap();
            let a = self.plans[target.class].stats(false);
            let hit = (6 + self.victories.min(8) - defence - a.out[14]).max(0);
            target.damage += hit;
            c.damage += hit;
            if target.damage > a.armour && target.disabled.is_none() {
                target.disabled = [11, 12, 17, 8, 0].into_iter().find(|&k| a.out[k] > 0)
            }
        }
        c.round += 1;
        if c.round < 4 {
            f.contact = Some(c);
            let state = if c.hull == 0 {
                "Neutralized"
            } else if radar >= range {
                "Locked"
            } else if thermal >= range {
                "Heat trace"
            } else {
                "Searching"
            };
            return format!(
                "{state}  /  {range} M km  /  {dealt} dealt  /  {} hostile HP",
                c.hull
            );
        }
        let result = if c.hull == 0 {
            self.victories += 1;
            self.salvage += 35;
            "Raider destroyed"
        } else {
            "Raider escaped"
        };
        format!(
            "{result}  /  {} damage  /  {} t wrecks",
            c.damage, self.salvage
        )
    }
}
