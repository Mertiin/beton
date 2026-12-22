use crate::{cave::Cave, weapon::*};
use beton::{Rng, Vec3 as V};
pub const DT: f32 = 1. / 120.;
const LIMIT: usize = 480;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_uses_custom_spread_cooldown_and_fragments() {
        let mut a = Arena::new(1, true);
        let mut g = DEFAULTS[0];
        g[2] = 3;
        g[3] = 30;
        g[5] = 150;
        g[8] = 4;
        a.shoot(0, g);
        a.shoot(0, g);
        assert_eq!(a.shots.len(), 3);
        assert!(a.shots[0].v.y < a.shots[2].v.y);
        for _ in 0..20 {
            a.tick([Keys::default(); 2], [g; 2]);
        }
        assert_eq!(a.shots.len(), 12);
        assert!(a.shots.iter().all(|s| s.g[8] == 0));
        assert!(a.miners.iter().all(|m| m.hp == 100));
    }

    #[test]
    fn sticky_pod_waits_then_releases_custom_shards() {
        let mut a = Arena::new(1, true);
        let mut g = DEFAULTS[0];
        g[13] = 1;
        g[8] = 5;
        g[18] = 4;
        g[23] = 3;
        g[21] = 50;
        a.shots.push(Shot {
            p: point(218., 224.),
            v: point(0., 240.),
            owner: 0,
            g,
            t: 0.15,
        });
        for _ in 0..10 {
            a.tick([Keys::default(); 2], [g; 2]);
        }
        assert_eq!(a.shots[0].g[13], 4);
        for _ in 0..10 {
            a.tick([Keys::default(); 2], [g; 2]);
            if a.shots.len() == 5 {
                break;
            }
        }
        assert_eq!(a.shots.len(), 5);
        for shot in &a.shots {
            assert_eq!(shot.g[11], 4);
            assert_eq!(shot.g[10], 3);
            assert_eq!(shot.g[7], 27);
            assert_eq!(shot.g[8], 0);
        }
    }

    #[test]
    fn landings_vary_and_fit() {
        let mut positions = std::collections::HashSet::new();
        for seed in 1..=16 {
            let a = Arena::new(seed, false);
            for m in &a.miners {
                assert!(!m.blocked(&a.map, m.pos));
                assert!(m.blocked(&a.map, m.pos + V::Y));
                positions.insert((m.pos.x as i32, m.pos.y as i32));
            }
            assert!((a.miners[0].pos - a.miners[1].pos).length() >= 180.);
        }
        assert!(positions.len() > 28);
    }
    #[test]
    fn duel_damage_respawn_and_victory() {
        let mut a = Arena::new(942, false);
        a.miners = [Miner::new(0), Miner::new(1)];
        for _ in 0..90 {
            a.tick([Keys::default(); 2], [DEFAULTS[0]; 2]);
        }
        for m in &a.miners {
            assert!(!m.blocked(&a.map, m.pos));
        }
        let mut g = DEFAULTS[0];
        g[7] = 100;
        g[6] = 3;
        g[1] = 0;
        a.miners[0].angle = 0.;
        a.shoot(0, g);
        for _ in 0..90 {
            a.tick([Keys::default(); 2], [g; 2]);
        }
        assert_eq!(a.miners[1].lives, 3);
        assert_eq!(a.miners[0].kills, 1);
        let hit = Shot {
            p: a.miners[1].pos,
            v: V::ZERO,
            g,
            t: 0.,
            owner: 0,
        };
        a.explode(hit);
        assert_eq!(a.miners[1].lives, 3);
        a.miners[1].inv = 0.;
        a.miners[1].lives = 1;
        a.explode(hit);
        assert_eq!(a.winner, Some(0));
    }

    #[test]
    fn max_burst_is_bounded_and_stone_survives() {
        let mut a = Arena::new(942, true);
        let mut g = FIELDS.map(|(_, _, hi)| hi);
        g[9] = 60;
        g[5] = 150;
        for _ in 0..120 {
            a.shoot(0, g);
            a.tick([Keys::default(); 2], [g; 2]);
            assert!(a.shots.len() <= LIMIT && a.sparks.len() <= 850);
        }
        let mut map = Cave::new(942, false);
        map.cut(232, 128, 40);
        assert_eq!(map.at(232, 128), 2);
        assert_eq!(map.at(232, 150), 0);
    }
}
pub fn point(x: f32, y: f32) -> V {
    V::new(x, y, 0.)
}
fn dir(a: f32) -> V {
    point(a.cos(), a.sin())
}
#[derive(Clone, Copy, Default)]
pub struct Keys {
    pub walk: f32,
    pub aim: f32,
    pub jump: bool,
    pub fire: bool,
    pub dig: bool,
    pub hook: bool,
    pub reel: f32,
}
#[derive(Clone, Copy)]
pub struct Rope {
    pub tip: V,
    flight: Option<V>,
    pub length: f32,
}
impl Rope {
    fn advance(&mut self, c: &Cave, pos: V, vel: &mut V, reel: f32) -> bool {
        if let Some(direction) = self.flight {
            // Trace every pixel so the hook catches thin ledges.
            for _ in 0..5 {
                self.tip += direction;
                let distance = (self.tip - pos).length();
                if distance > 185. {
                    return false;
                }
                if c.at(self.tip.x as i32, self.tip.y as i32) != 0 {
                    self.flight = None;
                    self.length = (distance * 0.85).max(10.);
                    break;
                }
            }
            return true;
        }
        if c.at(self.tip.x as i32, self.tip.y as i32) == 0 {
            return false;
        }
        self.length = (self.length + reel * 105. * DT).clamp(10., 185.);
        let delta = self.tip - pos;
        let stretch = delta.length() - self.length;
        if stretch > 0. {
            // Dampen radial motion only. A slack line exerts no force.
            let normal = delta.normalize();
            let tension = (stretch * 320. - vel.dot(normal) * 24.).clamp(0., 4200.);
            *vel += normal * (tension * DT);
        }
        true
    }
}
pub struct Miner {
    pub pos: V,
    pub vel: V,
    pub face: f32,
    pub angle: f32,
    pub hp: i32,
    pub lives: i32,
    pub kills: i32,
    pub delay: f32,
    pub inv: f32,
    pub rope: Option<Rope>,
    pub slot: usize,
    pub stride: f32,
    pub chill: f32,
}
// Sample tunnel floors in random columns. Prefer space around the body
// and separation from both the opponent and the previous death.
fn landing(map: &Cave, rng: &mut Rng, opponent: Option<V>, death: Option<V>) -> V {
    let mut best = None;
    for _ in 0..96 {
        let x = rng.range(14., 594.) as i32;
        let start = rng.range(0., 360.) as i32;
        for offset in 0..360 {
            let y = 12 + (start + offset) % 360;
            if map.at(x, y + 6) == 0 || map.at(x, y) != 0 {
                continue;
            }
            if (-6..=5).any(|dy| (-5..=5).any(|dx| map.at(x + dx, y + dy) != 0)) {
                continue;
            }
            let p = point(x as f32, y as f32);
            let score = opponent.map_or(180., |q| (p - q).length()).min(180.)
                + death.map_or(90., |q| (p - q).length()).min(90.);
            if score >= 270. {
                return p;
            }
            if best.is_none_or(|(v, _)| score > v) {
                best = Some((score, p));
            }
        }
    }
    // Even if all dirt has been blasted away, the central passage stays open.
    best.map_or(point(304., 185.), |(_, p)| p)
}
impl Miner {
    pub(super) fn new(i: usize) -> Self {
        Self {
            pos: point(240. + 128. * i as f32, 197.),
            vel: V::ZERO,
            face: if i == 0 { 1. } else { -1. },
            angle: -0.08,
            hp: 100,
            lives: 4,
            kills: 0,
            delay: 0.,
            inv: 0.,
            rope: None,
            slot: i,
            stride: 0.,
            chill: 0.,
        }
    }
    pub fn aim(&self) -> V {
        point(self.angle.cos() * self.face, self.angle.sin())
    }
    fn blocked(&self, c: &Cave, p: V) -> bool {
        let (x, y) = (p.x.round() as i32, p.y.round() as i32);
        (-5..=5).any(|dy| (-3..=3).any(|dx| c.at(x + dx, y + dy) != 0))
    }
    fn update(&mut self, c: &mut Cave, mut k: Keys) {
        if self.chill > 0. {
            self.chill -= DT;
            k.walk *= 0.29;
            k.aim *= 0.6;
            k.reel *= 0.4;
        }
        self.delay = (self.delay - DT).max(0.);
        self.inv = (self.inv - DT).max(0.);
        self.angle = (self.angle + k.aim * DT * 2.7).clamp(-1.56, 1.56);
        if k.walk != 0. {
            self.face = k.walk.signum();
        }
        let aim = self.aim();
        if k.dig {
            let p = self.pos + aim * 9.;
            c.cut(p.x as i32, p.y as i32, 11);
        }
        let floor = self.blocked(c, self.pos + V::Y);
        if k.hook {
            self.rope = if self.rope.is_some() {
                None
            } else {
                Some(Rope {
                    tip: self.pos,
                    flight: Some(aim),
                    length: 0.,
                })
            };
        } else if k.jump && self.rope.take().is_none() && floor {
            self.vel.y = -116.;
        }
        if let Some(rope) = &mut self.rope {
            if !rope.advance(c, self.pos, &mut self.vel, k.reel) {
                self.rope = None;
            }
        }
        if !floor && self.rope.is_some() {
            self.vel.x = (self.vel.x * 0.998 + k.walk * 310. * DT).clamp(-230., 230.);
        } else if floor {
            self.vel.x += (k.walk * 79. - self.vel.x) * 0.19;
        } else {
            self.vel.x = self.vel.x * 0.995 + k.walk * 155. * DT;
            self.vel.x = self.vel.x.clamp(-230., 230.);
        }
        self.vel.y = (self.vel.y + 310. * DT).clamp(-225., 225.);
        let n = (self.vel.length() * DT).ceil().max(1.) as i32;
        for _ in 0..n {
            let dx = self.vel.x * DT / n as f32;
            let side = self.pos + point(dx, 0.);
            if !self.blocked(c, side) {
                self.pos = side;
                self.stride += dx.abs();
            } else if floor && !self.blocked(c, side - point(0., 2.)) {
                self.pos = side - point(0., 2.);
            } else {
                self.vel.x = 0.;
            }
            let down = self.pos + point(0., self.vel.y * DT / n as f32);
            if self.blocked(c, down) {
                self.vel.y = 0.;
            } else {
                self.pos = down;
            }
        }
    }
}
#[derive(Clone, Copy)]
pub struct Shot {
    pub p: V,
    pub v: V,
    pub g: Gun,
    t: f32,
    owner: usize,
}
pub struct Spark {
    pub p: V,
    pub v: V,
    pub life: f32,
    pub color: u32,
}
pub struct Arena {
    pub map: Cave,
    pub miners: [Miner; 2],
    pub shots: Vec<Shot>,
    pub sparks: Vec<Spark>,
    pub winner: Option<usize>,
    pub lab: bool,
    pub hits: i32,
    pub damage: i32,
    rng: Rng,
}
impl Arena {
    pub fn new(seed: u64, lab: bool) -> Self {
        let mut miners = [Miner::new(0), Miner::new(1)];
        let map = Cave::new(seed, lab);
        let mut rng = Rng::new(seed);
        if lab {
            miners[0].pos = point(218., 209.);
            miners[1].pos = point(341., 209.);
        } else {
            miners[0].pos = landing(&map, &mut rng, None, None);
            miners[1].pos = landing(&map, &mut rng, Some(miners[0].pos), None);
            miners[0].face = if miners[0].pos.x < miners[1].pos.x {
                1.
            } else {
                -1.
            };
            miners[1].face = -miners[0].face;
        }
        Self {
            map,
            miners,
            shots: vec![],
            sparks: vec![],
            winner: None,
            lab,
            hits: 0,
            damage: 0,
            rng,
        }
    }
    pub fn shoot(&mut self, i: usize, g: Gun) {
        let m = &mut self.miners[i];
        if m.delay > 0. {
            return;
        }
        m.delay = g[9] as f32 / 1000.;
        let a = m.aim().y.atan2(m.aim().x);
        for j in 0..g[2] {
            if self.shots.len() >= LIMIT {
                break;
            }
            let spread = if g[2] == 1 {
                0.
            } else {
                j as f32 / (g[2] - 1) as f32 - 0.5
            };
            let arc = (g[3] as f32).to_radians();
            let offset = match g[12] {
                1 => std::f32::consts::TAU * j as f32 / g[2] as f32,
                2 => self.rng.range(-0.5, 0.5) * arc,
                3 => {
                    if j % 2 == 0 {
                        spread * arc * 0.4
                    } else {
                        std::f32::consts::PI + spread * arc * 0.4
                    }
                }
                _ => spread * arc,
            };
            let d = dir(a + offset);
            self.shots.push(Shot {
                p: m.pos + d * 4.,
                v: d * g[0] as f32,
                g,
                t: g[5] as f32 / 1000.,
                owner: i,
            });
        }
    }
    fn explode(&mut self, s: Shot) {
        let r = s.g[6];
        let reach = r as f32 + 7.;
        self.map.cut(s.p.x as i32, s.p.y as i32, r);
        for i in 0..2 {
            let opponent = self.miners[1 - i].pos;
            let m = &mut self.miners[i];
            let delta = m.pos - s.p;
            let d = delta.length();
            if s.g[14] == 1 && !self.lab && d < reach * 2.5 && d > 0.01 && m.inv <= 0. {
                m.vel -= delta.normalize() * (1. - d / (reach * 2.5)) * s.g[15] as f32 * 1.9;
            }
            if m.inv > 0. || d >= reach {
                continue;
            }
            // Direct hits inside the six-pixel collision radius deal full damage.
            let power = 1. - (d - 6.).max(0.) / (reach - 6.);
            let damage = (s.g[7] as f32 * power).ceil() as i32;
            if s.g[14] == 2 {
                m.chill = 1.35 * power
            }
            if self.lab {
                if i == 1 {
                    self.hits += 1;
                    self.damage += damage;
                }
                continue;
            }
            m.hp -= damage;
            let away = if d > 0.01 { delta.normalize() } else { V::ZERO };
            let push = match s.g[14] {
                1 => 0.,
                3 => 2.2,
                _ => 1.,
            };
            m.vel += (away - point(0., 0.4)) * (power * 1.42 * s.g[15] as f32 * push);
            if m.hp <= 0 {
                m.lives -= 1;
                if m.lives == 0 {
                    self.winner = Some(1 - i);
                }
                let spawn = landing(&self.map, &mut self.rng, Some(opponent), Some(m.pos));
                m.face = if spawn.x < opponent.x { 1. } else { -1. };
                m.pos = spawn;
                m.hp = 100;
                m.chill = 0.;
                m.inv = 1.5;
                m.rope = None;
                m.vel = V::ZERO;
                if s.owner != i {
                    self.miners[s.owner].kills += 1;
                }
                if self.winner.is_some() {
                    break;
                }
            }
        }
        for j in 0..s.g[8] {
            if self.shots.len() >= LIMIT {
                break;
            }
            let mut g = s.g;
            g[8] = 0;
            g[11] = g[18];
            g[4] = g[22];
            g[1] = g[25];
            g[13] = 0;
            g[5] = g[20];
            if g[23] > 0 {
                g[10] = g[23]
            }
            g[7] = (g[7] * g[21] / 100).max(1);
            g[6] = (r * g[24] / 100).max(2);
            let heading = s.v.y.atan2(s.v.x);
            let fan = if s.g[8] > 1 {
                j as f32 / (s.g[8] - 1) as f32 - 0.5
            } else {
                0.
            };
            let d = dir(match g[17] {
                1 => heading + fan * 1.6,
                2 => -std::f32::consts::FRAC_PI_2 + fan * 2.5,
                3 => heading + std::f32::consts::PI + fan * 1.6,
                _ => j as f32 * std::f32::consts::TAU / s.g[8] as f32,
            });
            self.shots.push(Shot {
                p: s.p,
                v: d * g[19] as f32,
                g,
                t: g[20] as f32 / 1000.,
                owner: s.owner,
            });
        }
        for j in 0..(12 + r) {
            if self.sparks.len() >= 850 {
                break;
            }
            let v = dir(self.rng.range(0., 6.283)) * self.rng.range(14., 156.);
            self.sparks.push(Spark {
                p: s.p,
                v,
                life: self.rng.range(0.08, 0.44),
                color: if j % 3 == 0 {
                    0xffedb5
                } else if j % 3 == 1 {
                    color(s.g)
                } else {
                    0xb56729
                },
            });
        }
    }
    pub fn tick(&mut self, keys: [Keys; 2], guns: [Gun; 2]) {
        if self.winner.is_some() {
            return;
        }
        for (i, k) in keys.into_iter().enumerate() {
            if !self.lab {
                self.miners[i].update(&mut self.map, k);
            } else {
                self.miners[i].chill = (self.miners[i].chill - DT).max(0.);
                self.miners[i].delay = (self.miners[i].delay - DT).max(0.);
            }
            if k.fire {
                self.shoot(i, guns[i]);
            }
        }
        for i in (0..self.shots.len()).rev() {
            let mut s = self.shots[i];
            s.t -= DT;
            let age = s.g[5] as f32 / 1000. - s.t;
            if s.g[13] == 4 && s.t > 0. {
                self.shots[i] = s;
                continue;
            }
            if s.g[16] != 0 && self.sparks.len() < 700 && (age / DT).round() as i32 % 3 == 0 {
                let hue = match s.g[16] {
                    2 => COLORS[((age * 22.) as usize + i) % 6],
                    3 => 0xfff6b2,
                    _ => color(s.g),
                };
                let v = if s.g[16] == 3 {
                    point(self.rng.range(-45., 45.), self.rng.range(-60., 10.))
                } else {
                    V::ZERO
                };
                self.sparks.push(Spark {
                    p: s.p,
                    v,
                    life: 0.21,
                    color: hue,
                });
            }
            s.v.y += s.g[1] as f32 * DT;
            match s.g[11] {
                1 => {
                    let target = self.miners[1 - s.owner].pos;
                    let speed = s.v.length();
                    s.v =
                        (s.v + (target - s.p).normalize() * (speed * 5. * DT)).normalize() * speed;
                }
                3 => {
                    let age = s.g[5] as f32 / 1000. - s.t;
                    let perpendicular = point(-s.v.y, s.v.x);
                    s.v = (s.v + perpendicular * (DT * 10. * (age * 22.).cos())).normalize()
                        * s.v.length();
                }
                4 => {
                    let speed = s.v.length();
                    if speed > 0.01 {
                        s.v = s.v.normalize() * (speed + 400. * DT).min(510.)
                    }
                }
                5 => {
                    let back = self.miners[s.owner].pos - s.p;
                    if age > 0.24 && back.length() > 0.01 {
                        s.v += back.normalize() * (740. * DT);
                        if s.v.length() > 340. {
                            s.v = s.v.normalize() * 340.
                        }
                    }
                }
                _ => {}
            }
            let steps = (s.v.length() * DT * 2.).ceil().max(1.) as i32;
            let mut boom = s.t <= 0.;
            for _ in 0..steps {
                if boom {
                    break;
                }
                let p = s.p + s.v * (DT / steps as f32);
                let material = self.map.at(p.x as i32, p.y as i32);
                if material == 1 && s.g[11] == 2 {
                    self.map.cut(p.x as i32, p.y as i32, 4);
                    s.p = p;
                } else if material != 0 {
                    if s.g[4] == 0 && matches!(s.g[13], 1 | 3) {
                        s.g[13] = 4;
                        break;
                    }
                    if s.g[4] == 0 {
                        boom = true;
                        break;
                    }
                    s.g[4] -= 1;
                    let normal = if self.map.at(p.x as i32, s.p.y as i32) != 0 {
                        V::X * -s.v.x.signum()
                    } else {
                        V::Y * -s.v.y.signum()
                    };
                    s.v = s.v.bounce(normal, 0.77, 0.93);
                } else {
                    s.p = p;
                }
                if self.miners.iter().enumerate().any(|(j, m)| {
                    s.g[13] != 3
                        && j != s.owner
                        && m.inv <= 0.
                        && (s.p - m.pos).length()
                            < if s.g[13] == 2 {
                                (s.g[6] as f32 * 0.8 + 5.).min(28.)
                            } else {
                                6.
                            }
                }) {
                    boom = true;
                }
            }
            if boom {
                self.shots.swap_remove(i);
                self.explode(s);
                if self.winner.is_some() {
                    return;
                }
            } else {
                self.shots[i] = s;
            }
        }
        self.sparks.retain_mut(|p| {
            p.p += p.v * DT;
            p.v.y += 215. * DT;
            p.life -= DT;
            p.life > 0.
        });
    }
}
