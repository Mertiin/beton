use super::*;
pub const MISSILE: usize = SYSTEMS;
pub const BEAMS: [&str; 4] = ["Laser", "Railgun", "Particle beam", "Plasma cannon"];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tune {
    pub tag: [u8; 12],
    pub a: u8,
    pub b: u8,
    pub model: u8,
}
impl Default for Tune {
    fn default() -> Self {
        Self {
            tag: [0; 12],
            a: 1,
            b: 1,
            model: 0,
        }
    }
}
impl Tune {
    pub fn name(self) -> String {
        String::from_utf8_lossy(&self.tag)
            .trim_end_matches('\0')
            .to_string()
    }
}
impl Navy {
    pub fn known(&self, p: &Plan) -> bool {
        p.fit
            .iter()
            .enumerate()
            .all(|(i, m)| m.tune.is_none() || self.catalog.contains(&m.project(i)))
            && p.munition.is_none_or(|q| {
                q.kind == MISSILE && self.catalog.contains(&q) && q.round() == p.round
            })
    }
}
impl Project {
    pub fn custom_valid(self) -> bool {
        let Some(t) = self.tune else { return false };
        let name = t.name();
        self.kind <= MISSILE
            && (1..=if self.kind == MISSILE { 6 } else { 8 }).contains(&self.size)
            && (1..=if self.kind == MISSILE { 6 } else { 5 }).contains(&self.rating)
            && (1..=5).contains(&t.a)
            && (1..=5).contains(&t.b)
            && (t.model == 0 || self.kind == 11 && t.model < 4)
            && !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    }
    pub fn mount(self, count: i64) -> Mount {
        Mount {
            size: self.size,
            rating: self.rating,
            count,
            tune: self.tune,
        }
    }
    pub fn round(self) -> Round {
        let t = self.tune.unwrap_or_default();
        Round {
            payload: self.size,
            motor: self.rating,
            endurance: t.a.into(),
            guidance: t.b.into(),
        }
    }
    pub fn family(self) -> &'static str {
        match self.kind {
            MISSILE => "Missile",
            11 => BEAMS[self.tune.unwrap_or_default().model as usize],
            i => MODULES[i].0,
        }
    }
    pub fn fit(self, p: &mut Plan) {
        if self.kind == MISSILE {
            p.munition = Some(self);
            p.round = self.round()
        } else {
            p.fit[self.kind] = self.mount(p.fit[self.kind].count.max(1))
        }
    }
}
impl Mount {
    fn modifiers(self) -> (i64, i64, usize) {
        let t = self.tune.unwrap_or_default();
        (t.a.into(), t.b.into(), t.model as usize)
    }
    pub fn extra_mass(self, i: usize) -> i64 {
        if self.tune.is_none() {
            return 0;
        }
        let (a, b, f) = self.modifiers();
        if matches!(i, 0 | 7..=9 | 11 | 12) {
            (a + b - 2) * if i == 0 { 5 } else { 3 } + [0, 4, 8, 6][f]
        } else {
            (a - 1) * 3
        }
    }
    pub fn tuned_output(self, i: usize, base: i64) -> i64 {
        let (a, b, f) = self.modifiers();
        match i {
            0 => base * (4 + a) / 5,
            8 | 9 | 7 => base * (4 + a) / (4 + b),
            11 => base * [100, 80, 75, 150][f] / 100,
            12 => base + a - 1,
            _ => base * (3 + a) / 4,
        }
    }
    pub fn burn(self) -> i64 {
        let (a, b, _) = self.modifiers();
        self.size * (10 + 4 * self.rating * self.rating) * (4 + a * a) / (4 + b)
    }
    pub fn draw(self) -> i64 {
        let (_, b, f) = self.modifiers();
        (self.unit(11) * [4, 2, 6, 5][f] / (3 + b)).max(1)
    }
    pub fn reach(self) -> i64 {
        let (a, _, f) = self.modifiers();
        [10, 7, 18, 5][f] + (a - 1) * 4
    }
    pub fn tracking(self) -> i64 {
        self.tune.map_or(100, |t| i64::from(t.b) * 3 + 3)
    }
    pub fn cooldown(self, i: usize) -> usize {
        let Some(t) = self.tune else { return 1 };
        let load = if i == 12 {
            i64::from(t.a) + self.size
        } else {
            self.size + self.rating
        };
        ((load + 1) / (i64::from(t.b) + 1)).clamp(1, 4) as usize
    }
    pub fn capacity(self) -> i64 {
        if self.tune.is_none() {
            24
        } else {
            self.size * 4 + self.rating * 2
        }
    }
}
