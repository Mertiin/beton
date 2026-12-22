use super::*;
use crate::{cave::shade, glyph::glyph5x7};

const ITEMS: &[(Key, &str, &str, &str)] = &[
    (Key::KeyL, "L", "LOCAL DUEL", "TWO PLAYERS  /  ONE KEYBOARD"),
    #[cfg(target_arch = "wasm32")]
    (Key::KeyU, "U", "ONLINE DUEL", "HOST OR JOIN A PRIVATE ROOM"),
    (
        Key::KeyB,
        "B",
        "WEAPON LAB",
        "BUILD AND TEST CUSTOM WEAPONS",
    ),
    (Key::KeyH, "H", "CONTROLS", "MODERN AND CLASSIC LAYOUTS"),
];
const TOP: i32 = 112;
const STEP: i32 = 34;

#[derive(Default)]
pub(super) struct Menu {
    selected: usize,
    cursor: Option<(i32, i32)>,
    started: bool,
    backdrop: Vec<u8>,
    time: f32,
}
impl Burrow {
    pub(super) fn menu_input(&mut self, k: &Input, p: (i32, i32)) {
        let m = &mut self.menu;
        let hovered = (0..ITEMS.len()).find(|&i| inside(p, 164, TOP + i as i32 * STEP, 184, 28));
        if m.cursor != Some(p) {
            m.cursor = Some(p);
            if let Some(i) = hovered {
                m.selected = i;
            }
        }
        let step = k.pressed(Key::ArrowDown) as i32 - k.pressed(Key::ArrowUp) as i32;
        m.selected = (m.selected as i32 + step).rem_euclid(ITEMS.len() as i32) as usize;
        let index = if k.pointer_pressed() {
            hovered
        } else if k.pressed(Key::Enter) {
            Some(m.selected)
        } else {
            ITEMS.iter().position(|(key, ..)| k.pressed(*key))
        };
        let Some(i) = index else { return };
        m.selected = i;
        match ITEMS[i].0 {
            Key::KeyL => {
                m.started = true;
                self.change(Mode::Duel);
            }
            #[cfg(target_arch = "wasm32")]
            Key::KeyU => self.open_room(),
            Key::KeyB => self.change(Mode::Lab),
            Key::KeyH => self.change(Mode::Help),
            _ => {}
        }
    }
}
impl Menu {
    pub(super) fn draw(&mut self, s: &mut Screen, dt: f32) {
        if self.backdrop.is_empty() {
            cavern(s);
            self.backdrop = s.data.clone();
        } else {
            s.data.copy_from_slice(&self.backdrop);
        }
        self.time = (self.time + dt) % 600.;
        for i in 0..44 {
            let t = self.time * (3. + (i % 6) as f32);
            let x = 20 + (i * 137) % 470 + ((t * 0.25 + i as f32).sin() * 5.) as i32;
            let y = 36 + (i * 41 + t as i32) % 236;
            if !(153..359).contains(&x) {
                s.pixel(x, y, shade(GOLD, ((t * 0.35).sin() * 60.) as i32 - 60));
            }
        }
        for (i, &(_, key, label, _)) in ITEMS.iter().enumerate() {
            let y = TOP + STEP * i as i32;
            let active = i == self.selected;
            let fg = if active { INK } else { WHITE };
            let label = if i == 0 && self.started {
                "RESUME"
            } else {
                label
            };
            s.rect(163, y + 2, 186, 29, 0x0b0809);
            s.rect(164, y, 184, 28, if active { 0xb86714 } else { 0x72442b });
            s.rect(166, y + 2, 180, 24, if active { GOLD } else { 0x321f18 });
            s.rect(166, y, 180, 2, if active { WHITE } else { 0xa36a42 });
            lettering(s, 256, y + 7, label, 2, fg);
            s.rect(173, y + 7, 14, 14, if active { 0x65310d } else { INK });
            s.label(178, y + 10, key, if active { WHITE } else { MUTED });
            if active {
                lettering(s, 331, y + 7, ">", 2, INK);
            }
        }
        s.center(
            256,
            TOP + STEP * ITEMS.len() as i32 + 6,
            if self.selected == 0 && self.started {
                "CONTINUE YOUR LOCAL DUEL"
            } else {
                ITEMS[self.selected].3
            },
            MUTED,
        );
    }
}
fn lettering(s: &mut Screen, cx: i32, y: i32, text: &str, scale: i32, color: u32) {
    let left = cx - (text.len() as i32 * 6 - 1) * scale / 2;
    for (i, ch) in text.bytes().enumerate() {
        for (row, bits) in glyph5x7(ch).into_iter().enumerate() {
            for col in 0..5 {
                if bits & (16 >> col) != 0 {
                    s.rect(
                        left + (i as i32 * 6 + col) * scale,
                        y + row as i32 * scale,
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }
    }
}
// Paint the title scene once, independently of the current match and its RNG.
fn cavern(s: &mut Screen) {
    let mut rng = Rng::new(219);
    for x in 0..WIDTH {
        let edge = x.min(WIDTH - 1 - x);
        let wave = |n: f32| ((x as f32 * n).sin() * 7.) as i32;
        let roof =
            12 + (100 - edge).max(0) / 2 + wave(0.13) + wave(0.042) + rng.range(0., 5.) as i32;
        let floor = if edge < 134 {
            220 + (edge - 90).abs() / 6 + wave(0.18) / 3
        } else {
            280 + wave(0.07) + wave(0.28) / 2
        };
        for y in 0..HEIGHT {
            let depth = (roof - y).max(y - floor);
            let d = (edge - 64).pow(2) + (y - 97).pow(2);
            let light = if depth >= 0 {
                0
            } else {
                (75 - d / 76).max(0) as u32
            };
            let col = if depth >= 0 {
                let rock = match depth {
                    0..=2 => 0xda8234,
                    3..=7 => 0x955121,
                    8..=19 => 0x643019,
                    _ => 0x321915,
                };
                shade(rock, rng.range(-13., 14.) as i32)
            } else if depth > -17 - wave(0.2) {
                0x442218
            } else if edge < 30 + ((y as f32 * 0.1).sin() * 7.) as i32 || depth > -33 - wave(0.043)
            {
                0x301b16
            } else {
                0x180f11
            };
            s.pixel(x, y, col + ((light << 16) | ((light / 2) << 8) | light / 6));
        }
    }
    for i in 0..2 {
        let x = if i == 0 { 64 } else { 447 };
        s.rect(x - 1, 0, 3, 88, INK);
        s.rect(x - 7, 86, 15, 20, INK);
        s.rect(x - 5, 89, 11, 14, 0xe4751a);
        s.rect(x - 4, 90, 9, 11, GOLD);
        s.rect(x - 2, 91, 5, 9, WHITE);
        s.rect(x - 9, 85, 19, 4, 0x502416);
        s.rect(x - 8, 86, 17, 1, 0xb05b26);
        s.rect(x - 9, 103, 19, 3, INK);
        // Enlarge the game's own miners on opposing shelves.
        let mut sprite = Screen::new();
        sprite.miner(&Miner::new(i), 16, 8, i);
        for y in 0..15 {
            for dx in 0..33 {
                let j = ((y * WIDTH + dx) * 4) as usize;
                let [r, g, b, a] = sprite.data[j..j + 4] else {
                    unreachable!()
                };
                if a != 0 {
                    let px = if i == 0 { 89 } else { 419 };
                    s.rect(
                        px + (dx - 16) * 4,
                        166 + y * 4,
                        4,
                        4,
                        u32::from_be_bytes([0, r, g, b]),
                    );
                }
            }
        }
    }
    for (y, c) in [
        (42, INK),
        (39, 0x893719),
        (36, 0xe27d23),
        (33, GOLD),
        (31, WHITE),
        (34, GOLD),
    ] {
        lettering(s, 256, y, "BURROW", 7, c);
    }
    s.center(256, 94, "C A V E R N   D U E L", WHITE);
    for x in [142, 328] {
        s.rect(x, 97, 42, 1, 0xad6a34);
    }
}
#[test]
fn menu_navigation_preserves_duel() {
    let mut game = Burrow::new();
    let mut tap = |key| {
        let mut k = Input::default();
        k.key_event(key, true);
        game.controls(&k, (0, 0));
        game.mode
    };
    assert!(tap(Key::KeyB) == Mode::Lab);
    assert!(tap(Key::Escape) == Mode::Menu);
    assert!(tap(Key::KeyH) == Mode::Help);
    assert!(tap(Key::Escape) == Mode::Menu);
    assert!(tap(Key::KeyL) == Mode::Duel);
    assert!(tap(Key::KeyB) == Mode::Lab);
    assert!(tap(Key::Escape) == Mode::Duel);
    assert!(tap(Key::Escape) == Mode::Menu);
    assert!(tap(Key::Enter) == Mode::Duel);
}
