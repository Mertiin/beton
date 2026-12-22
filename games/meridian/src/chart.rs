use fontdue::{Font, FontSettings, Metrics};
pub const WIDTH: i32 = 1280;
pub const HEIGHT: i32 = 768;
pub const BG: u32 = 0x03033d;
pub const GREEN: u32 = 0x68d88b;
pub const WHITE: u32 = 0xffffff;
pub const GOLD: u32 = 0xffdb60;
pub const GRAY: u32 = 0xdedede;
pub const INK: u32 = 0x090d28;
pub const CYAN: u32 = 0x50e2ff;
pub const EDGE: u32 = 0x9395ab;
pub type Point = (i32, i32);
pub fn inside((x, y): Point, a: i32, b: i32, w: i32, h: i32) -> bool {
    x >= a && x < a + w && y >= b && y < b + h
}

pub struct Screen {
    pub data: Vec<u8>,
    pub clip: [i32; 4],
    font: Vec<(Metrics, Vec<u8>)>,
    pub mouse: Point,
    pub click: bool,
}
impl Screen {
    pub fn new() -> Self {
        let font = Font::from_bytes(
            include_bytes!("../../flappy/assets/Roboto-Regular.ttf") as &[u8],
            FontSettings::default(),
        )
        .unwrap();
        let glyphs = [12., 14., 16.]
            .into_iter()
            .flat_map(|size| (32u8..127).map(move |c| (c, size)))
            .map(|(c, size)| font.rasterize(c as char, size))
            .collect();
        Self {
            data: vec![0; (WIDTH * HEIGHT * 4) as usize],
            clip: [0, 0, WIDTH, HEIGHT],
            font: glyphs,
            mouse: (0, 0),
            click: false,
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let [l, t, r, b] = self.clip;
        let x0 = x.max(l);
        let x1 = (x + w).min(r);
        if x0 >= x1 {
            return;
        }
        let rgba = [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255];
        for j in y.max(t)..(y + h).min(b) {
            let a = ((j * WIDTH + x0) * 4) as usize;
            for pixel in self.data[a..a + ((x1 - x0) * 4) as usize].chunks_exact_mut(4) {
                pixel.copy_from_slice(&rgba);
            }
        }
    }
    pub fn line(&mut self, x: i32, y: i32, a: i32, b: i32, c: u32) {
        let n = (x - a).abs().max((y - b).abs()).max(1);
        for i in 0..=n {
            self.rect(x + (a - x) * i / n, y + (b - y) * i / n, 1, 1, c);
        }
    }
    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.rect(x, y, w, 1, c);
        self.rect(x, y + h - 1, w, 1, c);
        self.rect(x, y, 1, h, c);
        self.rect(x + w - 1, y, 1, h, c);
    }
    pub fn circle(&mut self, (x, y): Point, r: i32, c: u32, fill: bool) {
        for j in -r..=r {
            let i = (((r * r - j * j) as f32).sqrt().round()) as i32;
            if fill {
                self.rect(x - i, y + j, 2 * i + 1, 1, c);
            } else {
                for d in [-i, i] {
                    self.rect(x + d, y + j, 1, 1, c);
                    self.rect(x + j, y + d, 1, 1, c);
                }
            }
        }
    }
    fn idx(b: u8, size: usize) -> usize {
        size * 95 + (b.clamp(32, 126) - 32) as usize
    }
    pub fn width(&self, msg: &str, size: usize) -> i32 {
        msg.bytes()
            .map(|b| self.font[Self::idx(b, size)].0.advance_width)
            .sum::<f32>()
            .round() as i32
    }
    pub fn text(&mut self, x: i32, y: i32, msg: &str, c: u32, size: usize) {
        let mut pen = x as f32;
        let [l, t, r, b] = self.clip;
        for ch in msg.bytes() {
            let (m, alpha) = &self.font[Self::idx(ch, size)];
            let left = pen.round() as i32 + m.xmin;
            let top = y + 11 + size as i32 * 2 - m.height as i32 - m.ymin;
            pen += m.advance_width;
            for j in 0..m.height {
                let py = top + j as i32;
                if py < t || py >= b {
                    continue;
                }
                for i in 0..m.width {
                    let px = left + i as i32;
                    if px < l || px >= r {
                        continue;
                    }
                    let a = alpha[m.width * j + i] as u32;
                    if a == 0 {
                        continue;
                    }
                    let k = ((py * WIDTH + px) * 4) as usize;
                    for (v, shift) in self.data[k..k + 3].iter_mut().zip([16, 8, 0]) {
                        *v = (((*v as u32) * (255 - a) + ((c >> shift) & 255) * a) / 255) as u8;
                    }
                }
            }
        }
    }
    pub fn center(&mut self, x: i32, y: i32, msg: &str, c: u32, size: usize) {
        self.text(x - self.width(msg, size) / 2, y, msg, c, size);
    }
    pub fn button(&mut self, x: i32, y: i32, w: i32, h: i32, msg: &str, on: bool) -> bool {
        let over = inside(self.mouse, x, y, w, h);
        self.rect(
            x,
            y,
            w,
            h,
            if on {
                0x18448b
            } else if over {
                0xe8f2ff
            } else {
                GRAY
            },
        );
        self.frame(x, y, w, h, if on { CYAN } else { 0x646474 });
        if !on {
            self.rect(x + 1, y + 1, w - 2, 1, WHITE);
            self.rect(x + 1, y + 1, 1, h - 2, WHITE);
        }
        self.center(
            x + w / 2,
            y + (h - 16) / 2,
            msg,
            if on { WHITE } else { INK },
            1,
        );
        self.click && over
    }
}
