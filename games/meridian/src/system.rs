use crate::chart::*;
use meridian::{Leg, World};
pub const NAMES: [&str; 6] = [
    "Haven",
    "Cinder",
    "Lumen",
    "Solis A   G2-V",
    "Vesper",
    "Ilex",
];
pub const XY: [Point; 6] = [
    (-125, 61),
    (186, -93),
    (-147, 43),
    (0, 0),
    (62, 55),
    (-26, -40),
];
pub const LAYERS: [&str; 12] = [
    "Planets",
    "Planet orbits",
    "Moons",
    "Moon orbits",
    "Asteroids",
    "Asteroid names",
    "Fleets",
    "Fleet labels",
    "Body names",
    "Fleet course",
    "Colony rings",
    "Survey sites",
];

pub struct View {
    pub layers: [bool; 12],
    pub scale: f32,
    pub origin: Point,
    pub selected: usize,
    drag: Option<Point>,
    pub belt: Vec<(Point, String)>,
}
impl View {
    pub fn new() -> Self {
        let names="Aster Elara Nysa Cato Pavo Mira Thalia Leto Celaeno Eris Aella Clio Rhea Enyo Pallas Tethys Chara Nyx Amalthea Eugenia Cyrene Vesta Eos Juno Nerina Phaedra Titania Maia Flora Hestia Themis Dione Ianthe Hilda Chiron Icarus Aegis Diana Bellona Egeria Daphne Metis Astraea Aglaia Iris Harmonia Eros Phoebe Echo Thisbe Hesperia Doris Aurora Ariadne Kalliope Hygiea Euterpe Althea Eunomia Psyche Hebe Europa Fortuna Thetis Irene Bamberga Selene Ceres Lutetia Thyra Leda Electra Puck Andromeda Io Melia Helene Nereid Ananke Chione Petra Galatea".split_whitespace().collect::<Vec<_>>();
        let mut belt = vec![];
        for i in 0..235 {
            let a = i as f32 * 2.399963;
            // Distribute the belt without placing a marker over another label.
            let mut radial = (i as u32).wrapping_mul(0x93779b97);
            radial ^= radial >> 16;
            let mut pos = (0, 0);
            for _ in 0..32 {
                radial = radial.wrapping_mul(1664525).wrapping_add(1013904223);
                let r = 246. + ((radial >> 8) % 246) as f32;
                pos = ((r * a.cos()) as i32, (r * a.sin()) as i32);
                if belt.iter().all(|&((x, y), _): &((i32, i32), String)| {
                    (pos.0 - x).abs() > 33 || (pos.1 - y).abs() > 28
                }) {
                    break;
                }
            }
            let name = if i < names.len() {
                names[i].to_owned()
            } else {
                format!("{} {}", 1980 + i % 51, (b'A' + (i % 26) as u8) as char)
            };
            belt.push((pos, name));
        }
        Self {
            layers: [true; 12],
            scale: 1.,
            origin: (768, 398),
            selected: 0,
            drag: None,
            belt,
        }
    }
    pub fn pos(&self, (x, y): Point) -> Point {
        (
            self.origin.0 + (self.scale * x as f32).round() as i32,
            self.origin.1 + (self.scale * y as f32).round() as i32,
        )
    }
    pub fn zoom(&mut self, f: f32) {
        self.scale = (self.scale * f).clamp(0.55, 3.0);
    }
    pub fn home(&mut self) {
        self.scale = 1.;
        self.origin = (768, 398);
    }
    pub fn render(&mut self, s: &mut Screen, w: &World, held: bool) {
        s.clip = [274, 76, WIDTH, HEIGHT];
        if !held {
            self.drag = None
        }
        if let Some(p) = self.drag {
            self.origin.0 = (self.origin.0 + s.mouse.0 - p.0).clamp(-500, 2020);
            self.origin.1 = (self.origin.1 + s.mouse.1 - p.1).clamp(-650, 1420);
            self.drag = Some(s.mouse);
        }
        let click = s.click && inside(s.mouse, 274, 76, 1006, 692);
        if click {
            self.drag = Some(s.mouse);
        }
        if self.layers[1] {
            for r in [48, 83, 139, 208] {
                s.circle(self.origin, (r as f32 * self.scale) as i32, 0x6a745e, false);
            }
        }
        if self.layers[3] {
            s.circle(self.pos(XY[0]), (28. * self.scale) as i32, 0x465573, false);
        }
        if self.layers[4] {
            let mut labels: Vec<(i32, i32, i32)> = Vec::new();
            for (i, (xy, name)) in self.belt.iter().enumerate() {
                let (x, y) = self.pos(*xy);
                if !inside((x, y), 279, 81, 995, 680) {
                    continue;
                }
                if click && inside(s.mouse, x - 7, y - 7, 15, 15) {
                    self.selected = i + NAMES.len()
                }
                s.circle((x, y), 4, 0x2424fc, true);
                s.circle(
                    (x, y),
                    6,
                    if self.selected == i + NAMES.len() {
                        GOLD
                    } else {
                        0x9ca3c5
                    },
                    false,
                );
                if self.layers[5] {
                    let width = s.width(name, 0) + 5;
                    if x - width / 2 > 274
                        && x + width / 2 < WIDTH
                        && y + 22 < HEIGHT
                        && !self.belt.iter().any(|(q, _)| {
                            let (a, b) = self.pos(*q);
                            (x - a).abs() < width / 2 + 6 && (b - y - 14).abs() < 13
                        })
                        && !labels
                            .iter()
                            .any(|&(a, b, d)| (y - b).abs() < 15 && (x - a).abs() < (width + d) / 2)
                    {
                        s.center(x, y + 8, name, GREEN, 0);
                        labels.push((x, y, width));
                    }
                }
            }
        }
        let (ax, ay) = self.pos(XY[0]);
        let (bx, by) = self.pos(XY[1]);
        let path = |f: f32| {
            (
                ax + ((bx - ax) as f32 * f) as i32,
                ay + ((by - ay) as f32 * f) as i32,
            )
        };
        if self.layers[9] {
            for i in 0..50 {
                let (x, y) = path(i as f32 / 50.);
                let (u, v) = path((i as f32 + 0.52) / 50.);
                s.line(x, y, u, v, 0x57649b);
            }
        }
        for (i, &xy) in XY.iter().enumerate() {
            if (i == 2 && !self.layers[2]) || (matches!(i, 0 | 1 | 4 | 5) && !self.layers[0]) {
                continue;
            }
            let (x, y) = self.pos(xy);
            if click && inside(s.mouse, x - 10, y - 10, 21, 21) {
                self.selected = i;
            }
            if i == 3 {
                s.circle((x, y), 4, 0xfffae0, true)
            } else {
                s.circle((x, y), 5, 0x2828ff, true);
                s.circle((x, y), 7, WHITE, false);
            }
            if i < 2 && self.layers[10] {
                s.circle((x, y), 10, GREEN, false);
            }
            if self.selected == i {
                s.frame(x - 13, y - 13, 27, 27, GOLD);
            }
            if self.layers[8] {
                s.center(x, y + if i == 2 { -24 } else { 14 }, NAMES[i], GREEN, 0);
            }
            if i == 2 && self.layers[11] && !w.surveyed {
                s.circle((x, y), 10, CYAN, false);
            }
        }
        for (i, g) in w.industry.navy.groups.iter().enumerate() {
            if g.due.is_none() {
                continue;
            }
            let (tx, ty) = self.pos(XY[g.mission.target()]);
            if self.layers[9] {
                s.line(ax, ay, tx, ty, 0x36679a)
            }
            if self.layers[6] {
                let p = g.progress(w.now);
                let x = ax + ((tx - ax) as f32 * p) as i32;
                let y = ay + ((ty - ay) as f32 * p) as i32;
                s.frame(x - 4, y - 4, 9, 9, CYAN);
                if self.layers[7] {
                    s.text(
                        x + 9,
                        y - 22 - i as i32 * 15,
                        &format!("G{}  {}", i + 1, g.mission.title()),
                        CYAN,
                        0,
                    )
                }
            }
        }
        if let Some(t) = w.industry.delivery {
            let (lx, ly) = self.pos(XY[2]);
            if self.layers[9] {
                s.line(ax, ay, lx, ly, 0x3fdbbe);
            }
            if self.layers[6] {
                let elapsed = meridian::RETURN - (t - w.now);
                let ratio = (elapsed.min(meridian::RETURN - elapsed) as f32
                    / (5. * meridian::DAY as f32))
                    .min(1.);
                let x = ax + ((lx - ax) as f32 * ratio) as i32;
                let y = ay + ((ly - ay) as f32 * ratio) as i32;
                s.rect(x - 3, y - 3, 7, 7, GREEN);
                if self.layers[7] {
                    s.text(
                        x - 105,
                        y + 8,
                        &format!("Ore convoy x{}", w.industry.convoy),
                        GREEN,
                        0,
                    );
                }
            }
        }
        if self.layers[6] {
            let (x, y) = path(w.progress());
            let d = if w.leg == Leg::Inbound { -1 } else { 1 };
            let (x, y) = (x + 17 * d, y - 8 * d);
            s.line(x - 5 * d, y - 3, x + 5 * d, y, GOLD);
            s.line(x - 5 * d, y + 3, x + 5 * d, y, GOLD);
            s.line(x - 5 * d, y - 3, x - 5 * d, y + 3, GOLD);
            if self.layers[7] {
                s.text(x + 7, y - 17, w.class.name, GOLD, 0);
            }
            if w.scan_due.is_some() {
                let (a, b) = self.pos(XY[2]);
                s.frame(a - 21, b - 4, 7, 7, CYAN);
                if self.layers[7] {
                    s.text(a - 79, b - 6, "Survey 01", CYAN, 0);
                }
            }
        }
        s.clip = [0, 0, WIDTH, HEIGHT];
    }
}
