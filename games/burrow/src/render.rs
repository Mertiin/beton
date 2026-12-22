use crate::{arena::*, cave::*, glyph::glyph5x7, weapon::*};
pub const WIDTH: i32 = 512;
pub const HEIGHT: i32 = 320;
pub const GOLD: u32 = 0xffc64a;
pub const INK: u32 = 0x100c0b;
pub const WHITE: u32 = 0xfff0cc;
pub const MUTED: u32 = 0xc6aa8a;
pub const TEAM: [u32; 2] = [0x5bcaff, 0xff6248];
pub struct Screen {
    pub data: Vec<u8>,
    clip: [i32; 4],
}
impl Screen {
    pub fn new() -> Self {
        Self {
            data: vec![0; (WIDTH * HEIGHT * 4) as usize],
            clip: [0, 0, WIDTH, HEIGHT],
        }
    }
    pub fn pixel(&mut self, x: i32, y: i32, c: u32) {
        let [a, b, r, d] = self.clip;
        if x < a || x >= r || y < b || y >= d {
            return;
        }
        let i = ((y * WIDTH + x) * 4) as usize;
        self.data[i..i + 4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for j in y..y + h {
            for i in x..x + w {
                self.pixel(i, j, c);
            }
        }
    }
    pub fn line(&mut self, x: i32, y: i32, a: i32, b: i32, c: u32) {
        let n = (x - a).abs().max((y - b).abs()).max(1);
        for i in 0..=n {
            self.pixel(x + (a - x) * i / n, y + (b - y) * i / n, c);
        }
    }
    pub fn label(&mut self, x: i32, y: i32, s: &str, c: u32) {
        for (i, ch) in s.bytes().enumerate() {
            for (j, row) in glyph5x7(ch).iter().enumerate() {
                for k in 0..5 {
                    if row & (16 >> k) != 0 {
                        self.pixel(x + i as i32 * 6 + k, y + j as i32, c);
                    }
                }
            }
        }
    }
    pub fn center(&mut self, x: i32, y: i32, s: &str, c: u32) {
        self.label(x - s.len() as i32 * 3, y, s, c);
    }
    pub fn button(&mut self, x: i32, y: i32, w: i32, s: &str, active: bool) {
        self.rect(x, y, w, 16, INK);
        self.rect(
            x + 1,
            y + 1,
            w - 2,
            13,
            if active { GOLD } else { 0x4a3529 },
        );
        self.rect(
            x + 1,
            y + 1,
            w - 2,
            1,
            if active { WHITE } else { 0x805b40 },
        );
        self.center(x + w / 2, y + 4, s, if active { INK } else { WHITE });
    }
    pub(super) fn miner(&mut self, m: &Miner, x: i32, y: i32, i: usize) {
        let tint = if m.inv > 0. && (m.inv * 12.) as i32 % 2 == 0 {
            WHITE
        } else {
            TEAM[i]
        };
        let flip = m.face as i32;
        let step = (m.stride * 0.25) as i32 % 2;
        // Hood, lamp, goggles, scarf and articulated boots.
        let rows = [
            "   ######   ",
            "  #oooooo#  ",
            " #oOOooooo# ",
            " #ooo###YY# ",
            "#ooo#wwwwww#",
            "#oo#wwww#ww#",
            " #od#bbbbb# ",
            "  #dddddd#  ",
            " #oooddoo#  ",
            " #oddddoo#  ",
            "  #######   ",
        ];
        for (dy, row) in rows.iter().enumerate() {
            for (dx, p) in row.bytes().enumerate() {
                let c = match p {
                    b'#' => 0x1b1012,
                    b'o' => tint,
                    b'O' => shade(tint, 65),
                    b'd' => shade(tint, -65),
                    b'Y' => GOLD,
                    b'w' => 0xe9ffff,
                    b'b' => 0x344351,
                    _ => continue,
                };
                self.pixel(x + flip * (dx as i32 - 5), y + dy as i32 - 7, c);
            }
        }
        for leg in [-1, 1] {
            self.rect(x + leg * (3 - step) - 2, y + 4, 5, 2, INK);
            self.rect(x + leg * (3 - step) - 1, y + 4, 3, 1, tint);
        }
        let a = m.aim();
        let ex = x + (a.x * 12.).round() as i32;
        let ey = y + (a.y * 12.).round() as i32;
        for j in -1..=1 {
            self.line(x, y + j, ex, ey + j, INK);
        }
        self.line(x, y, ex, ey, 0xb8a795);
        self.rect(ex - 1, ey - 1, 3, 3, 0x27201f);
        self.rect(x - 1, y - 1, 3, 3, 0xffb173);
        let (rx, ry) = (x + (a.x * 26.) as i32, y + (a.y * 26.) as i32);
        for d in [-3, -2, 2, 3] {
            self.pixel(rx + d, ry, tint);
            self.pixel(rx, ry + d, tint);
        }
        self.pixel(rx, ry, WHITE);
    }
    pub fn view(&mut self, a: &Arena, area: [i32; 4], cx: i32, cy: i32) {
        let [x, y, w, h] = area;
        self.clip = [x, y, x + w, y + h];
        let ox = x + w / 2 - cx.clamp(w / 2, W - w / 2);
        let oy = y + h / 2 - cy.clamp(h / 2, H - h / 2);
        for py in y..y + h {
            let k = ((py - oy) * W + x - ox) as usize;
            let start = ((py * WIDTH + x) * 4) as usize;
            for (dst, c) in self.data[start..start + 4 * w as usize]
                .chunks_exact_mut(4)
                .zip(&a.map.ink[k..k + w as usize])
            {
                dst.copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, *c as u8, 255]);
            }
        }
        for (i, m) in a.miners.iter().enumerate() {
            let (px, py) = (ox + m.pos.x.round() as i32, oy + m.pos.y.round() as i32);
            if let Some(rope) = m.rope {
                let h = rope.tip;
                self.rect(ox + h.x as i32 - 1, oy + h.y as i32 - 1, 3, 3, GOLD);
                self.line(px, py, ox + h.x as i32, oy + h.y as i32, WHITE);
            }
            self.miner(m, px, py, i);
            if m.chill > 0. {
                self.rect(px - 5, py - 9, 11, 1, 0x68edff);
                self.rect(px - 6, py + 5, 13, 2, 0x68edff)
            }
        }
        for s in &a.shots {
            let (px, py) = (ox + s.p.x as i32, oy + s.p.y as i32);
            let v = if s.g[13] == 4 || s.v.length() < 0.01 {
                point(0., 0.)
            } else {
                s.v.normalize() * 6.
            };
            if s.g[13] == 4 {
                self.rect(px - 3, py - 1, 7, 3, 0xff5570);
                self.rect(px - 1, py - 3, 3, 7, 0xff5570);
            }
            self.line(px, py, px - v.x as i32, py - v.y as i32, color(s.g));
            self.rect(px - 1, py - 1, 3, 3, color(s.g));
            self.pixel(px, py, WHITE);
        }
        for s in &a.sparks {
            self.rect(ox + s.p.x as i32, oy + s.p.y as i32, 2, 2, s.color);
        }
        self.clip = [0, 0, WIDTH, HEIGHT];
    }
    pub fn duel(&mut self, a: &Arena, bank: &Bank, classic: bool, viewer: Option<usize>) {
        if let Some(i) = viewer {
            let pos = a.miners[i].pos;
            self.view(
                a,
                [0, 0, WIDTH, 250],
                pos.x.round() as i32,
                pos.y.round() as i32,
            );
        } else {
            for (i, m) in a.miners.iter().enumerate() {
                let x = i as i32 * 258;
                self.view(
                    a,
                    [x, 0, 254, 250],
                    // Bias each camera toward the opponent without snapping on turns.
                    m.pos.x.round() as i32
                        + ((a.miners[1 - i].pos.x - m.pos.x) * 0.25).clamp(-36., 36.) as i32,
                    m.pos.y.round() as i32,
                );
            }
            self.rect(254, 0, 4, 250, 0x100a06);
        }
        self.rect(0, 250, 512, 70, 0x080707);
        for (i, m) in a.miners.iter().enumerate() {
            let x = if i == 0 { 8 } else { 320 };
            let g = bank[i][m.slot];
            self.label(
                x,
                258,
                match viewer {
                    Some(me) if me == i => {
                        if i == 0 {
                            "YOU  AZURE"
                        } else {
                            "YOU  EMBER"
                        }
                    }
                    Some(_) => {
                        if i == 0 {
                            "AZURE"
                        } else {
                            "EMBER"
                        }
                    }
                    None => {
                        if i == 0 {
                            "P1  AZURE"
                        } else {
                            "P2  EMBER"
                        }
                    }
                },
                TEAM[i],
            );
            self.label(x + 93, 258, &title(g, m.slot), color(g));
            for (j, (fraction, col)) in [
                (m.hp as f32 / 100., 0x8be03c),
                (1. - m.delay * 1000. / g[9] as f32, TEAM[i]),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 271 + j as i32 * 8;
                self.rect(x, y, 183, 5, 0x352922);
                self.rect(x, y, (183. * fraction.clamp(0., 1.)) as i32, 5, col);
                self.rect(
                    x,
                    y,
                    (183. * fraction.clamp(0., 1.)) as i32,
                    1,
                    shade(col, 55),
                );
            }
            self.label(
                x,
                291,
                &format!("KILLS {}   LIVES {}   HP {}", m.kills, m.lives, m.hp),
                WHITE,
            );
            self.label(
                x,
                305,
                if viewer.is_some_and(|me| me != i) {
                    "ONLINE DUEL"
                } else if classic {
                    if i == 0 || viewer.is_some() {
                        "LCTRL FIRE  LSHIFT + ALT ROPE"
                    } else {
                        "RCTRL FIRE  RALT + SHIFT ROPE"
                    }
                } else if i == 0 || viewer.is_some() {
                    "F FIRE  G DIG  E SWAP  Q ROPE"
                } else {
                    "K FIRE  L DIG  I SWAP  O ROPE"
                },
                MUTED,
            );
        }
        for y in 0..60 {
            for x in 0..96 {
                let k = ((y * H / 60) * W + x * W / 96) as usize;
                self.pixel(208 + x, 255 + y, a.map.ink[k]);
            }
        }
        for (i, m) in a.miners.iter().enumerate() {
            let x = 208 + m.pos.x as i32 * 96 / W;
            let y = 255 + m.pos.y as i32 * 60 / H;
            self.rect(x - 2, y - 2, 5, 5, INK);
            self.rect(x - 1, y - 1, 3, 3, TEAM[i]);
            self.pixel(x, y, WHITE);
        }
        if viewer.is_some() {
            self.button(460, 5, 46, "LEAVE", false);
        } else {
            self.button(6, 5, 64, "ESC MENU", false);
            self.button(208, 5, 96, "B  WEAPON LAB", true);
            self.button(460, 5, 46, "? HELP", false);
        }
        if let Some(i) = a.winner {
            self.rect(147, 92, 218, 58, INK);
            self.center(
                256,
                107,
                if i == 0 { "AZURE WINS" } else { "EMBER WINS" },
                TEAM[i],
            );
            self.center(256, 126, "ENTER  NEW CAVE", WHITE);
        }
    }
}
