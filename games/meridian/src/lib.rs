//! Cinder scenario. The simulation owns no wall clock or render state.
use serde::{Deserialize, Serialize};
mod naval;
pub use naval::*;
mod design;
pub use design::*;
mod economy;
pub use economy::*;
pub const DAY: i64 = 86400;
pub const SCAN: i64 = 6 * DAY;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Class {
    pub name: &'static str,
    pub capacity: i64,
    pub transit: i64,
    pub burn: i64,
}
pub const HAULER: Class = Class {
    name: "RELAY A",
    capacity: 1200,
    transit: 15 * DAY,
    burn: 100,
};
pub const EXPRESS: Class = Class {
    name: "RELAY B",
    capacity: 800,
    transit: 10 * DAY,
    burn: 175,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    Docked,
    Outbound,
    Loading,
    Inbound,
    Unloading,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Order {
    Dispatch,
    Recall,
    Repeat,
    Survey,
    Manage(Policy),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    pub industry: Industry,
    pub now: i64,
    pub class: Class,
    pub leg: Leg,
    pub due: i64,
    pub repeat: bool,
    pub fuel_aboard: bool,
    pub freight: i64,
    pub depot_fuel: i64,
    pub depot_prop: i64,
    pub scan_due: Option<i64>,
    pub surveyed: bool,
    pub launched: bool,
    pub log: Vec<(i64, String)>,
    // Stocks use unit-seconds (one tonne = DAY) to conserve partial production.
    fuel: i64,
    prop: i64,
    operating: i64,
    extracted: i64,
    stock: i64,
    received: i64,
    processed: i64,
    assembly: i64,
    history: Vec<(i64, Order)>,
}
impl World {
    pub fn new(express: bool) -> Self {
        Self {
            industry: Industry::default(),
            now: 0,
            class: if express { EXPRESS } else { HAULER },
            leg: Leg::Docked,
            due: 0,
            repeat: false,
            fuel_aboard: true,
            freight: 0,
            depot_fuel: 80,
            depot_prop: 7000 * DAY,
            scan_due: None,
            surveyed: false,
            launched: false,
            log: vec![
                (0, "Haven yard awaiting 400 t alloy".into()),
                (0, "Cinder needs fuel by day 18".into()),
            ],
            fuel: 18 * DAY,
            prop: 4000 * DAY,
            operating: 0,
            extracted: 0,
            stock: 600 * DAY,
            received: 0,
            processed: 0,
            assembly: 0,
            history: vec![],
        }
    }
    fn note(&mut self, s: impl Into<String>) {
        self.log.push((self.now, s.into()));
    }
    pub fn camp_fuel(&self) -> i64 {
        self.fuel
    }
    pub fn tank(&self) -> i64 {
        self.prop / DAY
    }
    pub fn ore(&self) -> i64 {
        self.stock / DAY
    }
    pub fn alloy(&self) -> i64 {
        self.processed / (2 * DAY)
    }
    pub fn raw(&self) -> i64 {
        (self.received - self.processed) / DAY
    }
    pub fn downtime(&self) -> i64 {
        self.now - self.operating
    }
    pub fn progress(&self) -> f32 {
        let t = (self.due - self.now) as f32 / self.class.transit as f32;
        match self.leg {
            Leg::Docked | Leg::Unloading => 0.,
            Leg::Loading => 1.,
            Leg::Outbound => 1. - t,
            Leg::Inbound => t,
        }
    }
    pub fn can_depart(&self) -> bool {
        self.leg == Leg::Docked
            && self.depot_prop + self.prop >= 4000 * DAY
            && (self.depot_fuel >= 40 || self.fuel_aboard)
    }
    fn depart(&mut self) {
        if !self.can_depart() {
            self.repeat = false;
            self.note("Route blocked. Check Haven depot");
            return;
        }
        if !self.fuel_aboard {
            self.depot_fuel -= 40;
            self.fuel_aboard = true;
        }
        self.freight = 0;
        self.depot_prop -= 4000 * DAY - self.prop;
        self.prop = 4000 * DAY;
        self.leg = Leg::Outbound;
        self.due = self.now + self.class.transit;
        self.note("Departed for Cinder with 40 t fuel")
    }
    pub fn order(&mut self, o: Order) -> bool {
        match o {
            Order::Manage(p) => {
                if !self.policy(p) {
                    return false;
                }
            }
            Order::Dispatch if self.can_depart() => self.depart(),
            Order::Repeat => {
                self.repeat = !self.repeat;
                self.note(if self.repeat {
                    "Repeat route enabled"
                } else {
                    "Repeat route disabled"
                })
            }
            Order::Recall if self.leg == Leg::Outbound => {
                self.repeat = false;
                self.due = self.now + (self.class.transit - (self.due - self.now));
                self.leg = Leg::Inbound;
                self.note("Recalled to Haven with fuel aboard");
                if self.due == self.now {
                    self.arrive();
                }
            }
            Order::Survey if self.scan_due.is_none() && !self.surveyed => {
                self.scan_due = Some(self.now + SCAN);
                self.note("Lumen geological survey started")
            }
            _ => return false,
        }
        self.history.push((self.now, o));
        true
    }
    fn arrive(&mut self) {
        match self.leg {
            Leg::Outbound => {
                self.fuel += 40 * DAY;
                self.fuel_aboard = false;
                self.freight = self.ore().min(self.class.capacity);
                self.stock -= self.freight * DAY;
                self.leg = Leg::Loading;
                self.due = self.now + DAY / 2;
                self.note(format!("Fuel delivered. Loading {} t ore", self.freight))
            }
            Leg::Loading => {
                self.leg = Leg::Inbound;
                self.due = self.now + self.class.transit;
                self.note("Ore shipment bound for Haven")
            }
            Leg::Inbound if self.fuel_aboard => {
                self.leg = Leg::Docked;
                self.note("Recall complete. Fuel retained")
            }
            Leg::Inbound => {
                self.leg = Leg::Unloading;
                self.due = self.now + DAY / 2;
                self.note("Docked at Haven. Unloading ore")
            }
            Leg::Unloading => {
                self.received += self.freight * DAY;
                self.freight = 0;
                self.leg = Leg::Docked;
                self.note("Ore transferred to Haven refinery");
                if self.repeat {
                    self.depart()
                }
            }
            Leg::Docked => {}
        }
    }
    // Advance to each discontinuity, including those crossed inside a fast frame.
    pub fn advance(&mut self, secs: i64) {
        let end = self.now + secs.max(0);
        while self.now < end {
            let rates = self.industry.rates();
            let mut dt = (end - self.now).min(self.industry.until_event(self.now, rates));
            let throughput = self.industry.refine();
            if self.leg != Leg::Docked {
                dt = dt.min(self.due - self.now);
            }
            if let Some(t) = self.scan_due {
                dt = dt.min(t - self.now);
            }
            if self.fuel > 0 {
                dt = dt.min(self.fuel);
            }
            let refining = self.processed < 800 * DAY;
            if refining && self.received >= 800 * DAY {
                dt = dt.min((800 * DAY - self.processed + throughput - 1) / throughput);
            }
            if !refining && !self.launched {
                dt = dt.min(2 * DAY - self.assembly);
            }
            debug_assert!(dt > 0);
            let mining = self.fuel > 0;
            if mining {
                self.fuel -= dt;
                self.operating += dt;
                let ore = (self.mining_rate() * dt).min(12000 * DAY - self.extracted);
                self.stock += ore;
                self.extracted += ore;
            }
            if matches!(self.leg, Leg::Outbound | Leg::Inbound) {
                self.prop -= self.class.burn * dt;
            }
            self.processed = (self.processed + throughput * dt).min(self.received);
            if !refining && !self.launched {
                self.assembly += dt;
            }
            self.now += dt;
            self.produce(dt, rates);
            if self.now == self.due && self.leg != Leg::Docked {
                self.arrive();
            }
            if self.scan_due == Some(self.now) {
                self.scan_due = None;
                self.surveyed = true;
                self.note("Lumen scan complete. 24000 t ore");
            }
            if mining && self.fuel == 0 {
                self.note("Cinder offline. Fuel exhausted");
            }
            if refining && self.processed >= 800 * DAY {
                self.note("Alloy ready. Assembly started");
            }
            if !self.launched && self.assembly == 2 * DAY {
                self.launched = true;
                self.note("Freighter launched at Haven");
            }
        }
    }
    pub fn mining_rate(&self) -> i64 {
        if self.fuel == 0 || self.extracted >= 12000 * DAY {
            0
        } else if self.industry.done(1) {
            60
        } else {
            40
        }
    }
    // Replay accepted orders rather than trusting a save's internal counters.
    pub fn save(&self) -> String {
        serde_json::to_string(&(1, self.class == EXPRESS, self.now, &self.history)).unwrap()
    }
    pub fn load(data: &str) -> Option<Self> {
        let (version, b, end, history): (u8, bool, i64, Vec<(i64, Order)>) =
            serde_json::from_str(data).ok()?;
        if version != 1 || !(0..=DAY * 365000).contains(&end) {
            return None;
        }
        let mut w = Self::new(b);
        for (t, o) in history {
            if !(w.now..=end).contains(&t) {
                return None;
            }
            w.advance(t - w.now);
            if !w.order(o) {
                return None;
            }
        }
        w.advance(end - w.now);
        Some(w)
    }
}
