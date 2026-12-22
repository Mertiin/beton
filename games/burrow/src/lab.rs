use super::*;
#[derive(Default)]
pub(super) struct Lab {
    tab: usize,
    pub naming: bool,
    pub moving: bool,
    pub slow: bool,
    pub time: f32,
    pub undo: Option<Gun>,
    buffer: String,
}
const PAGES: [&[usize]; 4] = [
    &[11, 12, 2, 3, 0, 1, 4, 9, 10, 16],
    &[13, 5, 14, 6, 7, 15, 8],
    &[8, 17, 18, 19, 25, 20, 22, 21, 24, 23],
    &[],
];
const TABS: [&str; 4] = ["SHOT", "IMPACT", "SHARDS", "RECIPES"];
impl Burrow {
    pub(super) fn type_name(&mut self, k: &Input) -> bool {
        if !self.lab.naming {
            return false;
        }
        use Key::*;
        if k.pressed(Enter) || k.pressed(Escape) || k.pointer_pressed() {
            if !k.pressed(Escape) {
                self.lab.undo = Some(self.draft);
                rename(&mut self.draft, self.lab.buffer.trim());
                self.message = "RENAMED"
            }
            self.lab.naming = false;
            return !k.pointer_pressed();
        }
        if k.pressed(Backspace) {
            self.lab.buffer.pop();
        }
        for (ch, key) in b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ".iter().zip([
            KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN,
            KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ, Digit0, Digit1,
            Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, Space,
        ]) {
            if k.pressed(key) && self.lab.buffer.len() < 8 {
                self.lab.buffer.push(*ch as char)
            }
        }
        true
    }
    fn replace(&mut self, g: Gun, msg: &'static str) {
        self.lab.undo = Some(self.draft);
        self.draft = g;
        self.message = msg;
        self.range.shots.clear();
        self.range.sparks.clear();
        self.range.miners[0].delay = 0.;
        self.range.hits = 0;
        self.range.damage = 0;
    }
    pub(super) fn lab_input(&mut self, k: &Input, p: (i32, i32)) {
        use Key::*;
        let click = |x, y, w| k.pointer_pressed() && inside(p, x, y, w, 16);
        if click(438, 16, 50) || k.pressed(Escape) {
            self.change(self.back);
            return;
        }
        if click(148, 16, 121) {
            self.lab.naming = true;
            self.lab.buffer.clear();
            return;
        }
        for i in 0..2 {
            if click(23 + i * 43, 39, 40) {
                self.select(i as usize, self.arena.miners[i as usize].slot)
            }
        }
        for i in 0..5 {
            if click(116 + i * 75, 39, 72) {
                self.select(self.player, i as usize)
            }
        }
        for i in 0..4 {
            if click(23 + i * 60, 67, 58) {
                self.lab.tab = i as usize
            }
        }
        if self.lab.tab == 3 {
            for i in 0..6 {
                if click(23, 91 + i * 31, 238) {
                    self.replace(recipe(i as usize), "RECIPE LOADED");
                }
            }
        }
        if k.pointer_pressed() {
            for (row, &i) in PAGES[self.lab.tab].iter().enumerate() {
                let y = 90 + row as i32 * 19;
                if !inside(p, 23, y, 238, 16) {
                    continue;
                }
                let (_, lo, hi) = FIELDS[i];
                let labels = choices(i);
                let prev = self.draft;
                let value = self.draft[i];
                if p.0 >= 103 && p.0 < 123 {
                    self.draft[i] = if value <= lo { hi } else { value - 1 }
                } else if p.0 >= 241 {
                    self.draft[i] = if value >= hi { lo } else { value + 1 }
                } else if p.0 >= 124 {
                    if labels.is_empty() {
                        self.drag = Some(i)
                    } else {
                        self.draft[i] = if value >= hi { lo } else { value + 1 }
                    }
                } else {
                    continue;
                }
                self.lab.undo = Some(prev);
                self.message = "EDITING"
            }
        }
        if let Some(i) = self.drag {
            let (_, lo, hi) = FIELDS[i];
            self.draft[i] =
                lo + ((hi - lo) as f32 * ((p.0 - 127) as f32 / 109.).clamp(0., 1.)).round() as i32
        }
        if !k.pointer_down() {
            self.drag = None
        }
        if click(273, 223, 70) || k.pressed(KeyT) {
            let g = roll(&mut self.rng);
            self.replace(g, "RANDOMIZED")
        }
        if click(346, 223, 68) {
            self.replace(DEFAULTS[self.slot], "STOCK LOADED")
        }
        if click(417, 223, 71) || k.pressed(KeyU) {
            if let Some(g) = self.lab.undo {
                self.replace(g, "SWAPPED BACK")
            }
        }
        if click(273, 245, 215) || k.pressed(Enter) {
            self.bank[self.player][self.slot] = self.draft;
            self.arena.miners[self.player].slot = self.slot;
            self.message = if save(&self.bank) {
                "EQUIPPED AND SAVED"
            } else {
                "EQUIPPED FOR SESSION"
            }
        }
        if click(273, 201, 105) || k.pressed(Space) {
            self.test = true
        }
        if click(381, 201, 107) {
            self.lab.slow = !self.lab.slow
        }
        if click(424, 67, 64) {
            self.range = Arena::new(37, true);
            self.lab.time = 0.
        }
        if click(350, 67, 71) {
            self.lab.moving = !self.lab.moving;
            if !self.lab.moving {
                self.range.miners[1].pos = point(341., 209.)
            }
        }
        if inside(p, 273, 93, 215, 91) && self.drag.is_none() {
            self.range.miners[0].angle = ((p.1 - 157) as f32).atan2((p.0 - 308).max(1) as f32);
            self.test |= k.pointer_pressed()
        }
    }
    pub(super) fn workshop(&mut self) {
        let s = &mut self.screen;
        s.rect(10, 8, 492, 304, INK);
        s.rect(11, 9, 490, 302, 0x966233);
        s.rect(12, 10, 488, 300, 0x211711);
        s.label(23, 21, "BURROW / WEAPON LAB", GOLD);
        let name = if self.lab.naming {
            format!("TYPE: {}-", self.lab.buffer)
        } else {
            format!("NAME: {}", title(self.draft, self.slot))
        };
        s.button(148, 16, 121, &name, self.lab.naming);
        s.label(
            286,
            21,
            if self.bank[self.player][self.slot] == self.draft {
                "EQUIPPED"
            } else {
                "UNSAVED DRAFT"
            },
            color(self.draft),
        );
        s.button(438, 16, 50, "BACK", false);
        for i in 0..2 {
            s.button(
                23 + i * 43,
                39,
                40,
                if i == 0 { "P1" } else { "P2" },
                self.player == i as usize,
            )
        }
        for i in 0..5 {
            s.button(
                116 + i as i32 * 75,
                39,
                72,
                &title(self.bank[self.player][i], i),
                self.slot == i,
            )
        }
        s.rect(23, 60, 465, 1, 0x805b40);
        for (i, t) in TABS.iter().enumerate() {
            s.button(23 + i as i32 * 60, 67, 58, t, self.lab.tab == i)
        }
        if self.lab.tab == 3 {
            for (i, (name, hint)) in RECIPES.iter().enumerate() {
                let y = 91 + i as i32 * 31;
                s.button(23, y, 238, name, self.draft == recipe(i));
                s.label(25, y + 18, hint, MUTED)
            }
        } else {
            for (row, &i) in PAGES[self.lab.tab].iter().enumerate() {
                let y = 90 + row as i32 * 19;
                let (name, lo, hi) = FIELDS[i];
                let v = self.draft[i];
                let labels = choices(i);
                let col = if matches!(i, 10 | 23) && v > 0 {
                    COLORS[(v - 1) as usize]
                } else {
                    color(self.draft)
                };
                s.label(24, y + 4, name, MUTED);
                s.button(103, y, 20, "<", false);
                s.button(241, y, 20, ">", false);
                if labels.is_empty() {
                    s.label(
                        100 - v.to_string().len() as i32 * 6,
                        y + 4,
                        &v.to_string(),
                        WHITE,
                    );
                    let n = (v - lo) * 109 / (hi - lo);
                    s.rect(127, y + 5, 110, 5, 0x513627);
                    s.rect(127, y + 5, n, 5, col);
                    s.rect(125 + n, y + 3, 4, 9, WHITE);
                } else {
                    s.rect(124, y + 1, 116, 13, 0x372519);
                    s.center(182, y + 4, labels[v as usize], col)
                }
            }
            if self.lab.tab == 1 {
                let hint = match self.draft[13] {
                    1 => "STICKS TO WALLS UNTIL FUSE ENDS",
                    2 => "POPS NEAR THE OTHER MINER",
                    3 => "TIMED ONLY / IGNORES MINERS",
                    _ => "EXPLODES ON CONTACT OR TIMEOUT",
                };
                s.label(24, 232, hint, GOLD);
                s.label(
                    24,
                    249,
                    match self.draft[14] {
                        1 => "PULLS BOTH MINERS TOWARD BLAST",
                        2 => "SLOWS MOVEMENT AND AIM",
                        3 => "EXTRA KNOCKBACK FOR TRICK SHOTS",
                        _ => "CUTS DIRT AND PUSHES MINERS",
                    },
                    MUTED,
                );
                s.label(24, 266, "TUNE FRAGMENTS UNDER SHARDS", MUTED)
            }
        }
        s.label(273, 71, "TEST RANGE", TEAM[self.player]);
        s.button(
            350,
            67,
            71,
            if self.lab.moving { "MOVING" } else { "STATIC" },
            self.lab.moving,
        );
        s.button(424, 67, 64, "REBUILD", false);
        s.rect(272, 92, 217, 93, 0x805b40);
        s.view(&self.range, [273, 93, 215, 91], 290, 190);
        s.label(
            274,
            188,
            &format!("HITS {}   DAMAGE {}", self.range.hits, self.range.damage),
            WHITE,
        );
        s.button(273, 201, 105, "FIRE / SPACE", false);
        s.button(
            381,
            201,
            107,
            if self.lab.slow {
                "SLOW 1/4"
            } else {
                "NORMAL 1/1"
            },
            self.lab.slow,
        );
        s.button(273, 223, 70, "RANDOM", false);
        s.button(346, 223, 68, "STOCK", false);
        s.button(417, 223, 71, "UNDO", false);
        s.button(273, 245, 215, "SAVE AND EQUIP / ENTER", true);
        s.center(
            380,
            269,
            if self.message.is_empty() {
                "CLICK RANGE TO FIRE"
            } else {
                self.message
            },
            color(self.draft),
        );
        s.rect(23, 285, 465, 1, 0x805b40);
        s.label(
            24,
            293,
            if self.lab.naming {
                "TYPE UP TO 8 LETTERS OR DIGITS / ENTER ACCEPT / ESC CANCEL"
            } else if self.lab.tab == 2 {
                "DAMAGE AND BLAST ARE PERCENT OF THE MAIN SHOT / B BACK"
            } else {
                "DRAG SLIDERS   T RANDOM   U UNDO   B BACK   SAVE BEFORE SWITCHING"
            },
            MUTED,
        )
    }
}
