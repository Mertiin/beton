use beton::Rng;
pub const W: i32 = 608;
pub const H: i32 = 384;
pub fn shade(c: u32, v: i32) -> u32 {
    let f = |s: u32| (((c >> s) & 255) as i32 + v).clamp(0, 255) as u32;
    (f(16) << 16) | (f(8) << 8) | f(0)
}
fn noise(x: i32, y: i32) -> i32 {
    let mut a = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0xacd7277d);
    a ^= a >> 16;
    a = a.wrapping_mul(0x45d9f3b);
    ((a ^ (a >> 16)) & 255) as i32 - 128
}
pub struct Cave {
    pub cells: Vec<u8>,
    pub ink: Vec<u32>,
}
impl Cave {
    pub fn new(seed: u64, lab: bool) -> Self {
        let mut r = Rng::new(seed);
        let mut s = Self {
            cells: vec![1; (W * H) as usize],
            ink: vec![0; (W * H) as usize],
        };
        for y in 0..H {
            for x in 0..W {
                let v = noise(x, y) / 7 + noise(x / 3, y / 3) / 11 + noise(x / 9, y / 8) / 19;
                let c = if noise(x / 16, (y + x / 3) / 12) > 92 {
                    0x9a5019
                } else {
                    0xa35818
                };
                s.ink[(x + y * W) as usize] = shade(c, v);
            }
        }
        // Wind branching tunnels from the center with a flat opening for the first duel.
        if lab {
            for x in 209..367 {
                s.cut(x, 190, 35);
            }
        } else {
            for i in 0..13 {
                let mut x = 304.;
                let mut y = 185.;
                let mut a = i as f32 * 2.4;
                for _ in 0..67 {
                    a += r.range(-0.45, 0.45);
                    x += a.cos() * 7.;
                    y += a.sin() * 7.;
                    s.cut(x as i32, y as i32, r.range(8., 16.) as i32);
                    if x < 12. || y < 12. || x > 596. || y > 372. {
                        break;
                    }
                }
            }
            for x in 205..404 {
                s.cut(x, 184, 20);
            }
            for i in 0..370 {
                let x = r.range(5., 603.) as i32;
                let y = r.range(5., 379.) as i32;
                let rad = if i < 36 {
                    r.range(7., 18.)
                } else {
                    r.range(1., 5.)
                } as i32;
                if (x - 304).abs() < 110 && (y - 190).abs() < 25 + rad {
                    continue;
                }
                s.rock(x, y, rad);
            }
            for (x, y, rad) in [
                (232, 128, 17),
                (360, 139, 9),
                (275, 236, 14),
                (408, 224, 17),
                (168, 212, 7),
                (316, 110, 5),
            ] {
                s.rock(x, y, rad);
            }
            // Landing shelves even if another passage intersects the spawn.
            for x in [240, 368] {
                for dx in -17..=17 {
                    for y in 204..212 {
                        let k = (x + dx + y * W) as usize;
                        s.cells[k] = 1;
                        s.ink[k] = shade(0xa35818, noise(x + dx, y) / 7);
                    }
                }
            }
        }
        s
    }
    fn rock(&mut self, cx: i32, cy: i32, r: i32) {
        for dy in -r..=r {
            for dx in -r..=r {
                let (x, y) = (cx + dx, cy + dy);
                if x < 0 || y < 0 || x >= W || y >= H {
                    continue;
                }
                let d = dx * dx + dy * dy + noise(x / 3, y / 3) * r / 52;
                if d > r * r {
                    continue;
                }
                let i = (x + y * W) as usize;
                let light =
                    (-(dx + dy) * 25 / r + 18 - d * 32 / (r * r) + noise(x, y) / 12) / 8 * 8;
                self.ink[i] = shade(
                    if d > r * r * 85 / 100 {
                        0x6a5650
                    } else {
                        0x928e85
                    },
                    light,
                );
                self.cells[i] = 2;
            }
        }
    }
    pub fn at(&self, x: i32, y: i32) -> u8 {
        if x < 1 || y < 1 || x >= W - 1 || y >= H - 1 {
            2
        } else {
            self.cells[(x + y * W) as usize]
        }
    }
    pub fn cut(&mut self, cx: i32, cy: i32, r: i32) {
        for y in (cy - r - 2).max(1)..=(cy + r + 2).min(H - 2) {
            for x in (cx - r - 2).max(1)..=(cx + r + 2).min(W - 2) {
                let i = (x + y * W) as usize;
                if self.cells[i] != 1 {
                    continue;
                }
                let d = (x - cx).pow(2) + (y - cy).pow(2) + noise(x, y) * r / 110;
                if d <= r * r {
                    self.cells[i] = 0;
                    self.ink[i] = shade(0x48230e, noise(x, y) / 22 + noise(x / 5, y / 6) / 24);
                } else if d <= (r + 2).pow(2) {
                    self.ink[i] = shade(0x763709, noise(x, y) / 8);
                }
            }
        }
    }
}
