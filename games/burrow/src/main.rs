//! Burrow — cavern artillery for local and online duels.
mod arena;
mod cave;
mod glyph;
mod lab;
mod menu;
#[cfg(any(target_arch = "wasm32", test))]
mod online;
mod render;
mod weapon;
use arena::*;
use beton::{
    run, Camera, Config, Context, Game, Input, Key, Projection, Rng, Sprite, TextureHandle, Vec3,
};
use render::*;
use weapon::*;

fn main() {
    run(
        Config {
            title: "Burrow".into(),
            width: 1024,
            height: 640,
            max_fps: Some(60),
        },
        Burrow::new(),
    )
    .expect("Burrow");
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Menu,
    Duel,
    Help,
    Lab,
}
struct Burrow {
    arena: Arena,
    range: Arena,
    screen: Screen,
    tex: Option<TextureHandle>,
    mode: Mode,
    back: Mode,
    menu: menu::Menu,
    bank: Bank,
    player: usize,
    slot: usize,
    draft: Gun,
    drag: Option<usize>,
    message: &'static str,
    seed: u64,
    rng: Rng,
    acc: f32,
    #[cfg(target_arch = "wasm32")]
    net: Option<online::Session>,
    classic: bool,
    hooks: [bool; 2],
    jumps: [bool; 2],
    fires: [bool; 2],
    test: bool,
    lab: lab::Lab,
}
fn inside((x, y): (i32, i32), a: i32, b: i32, w: i32, h: i32) -> bool {
    x >= a && x < a + w && y >= b && y < b + h
}
impl Burrow {
    fn new() -> Self {
        let bank = load();
        #[cfg(target_arch = "wasm32")]
        let seed = js_sys::Date::now() as u64;
        #[cfg(not(target_arch = "wasm32"))]
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        Self {
            arena: Arena::new(seed, false),
            range: Arena::new(37, true),
            screen: Screen::new(),
            tex: None,
            mode: Mode::Menu,
            back: Mode::Menu,
            menu: Default::default(),
            bank,
            player: 0,
            slot: 0,
            draft: bank[0][0],
            drag: None,
            message: "",
            seed,
            rng: Rng::new(seed),
            acc: 0.,
            #[cfg(target_arch = "wasm32")]
            net: None,
            classic: false,
            hooks: [false; 2],
            jumps: [false; 2],
            fires: [false; 2],
            test: false,
            lab: Default::default(),
        }
    }
    fn change(&mut self, mode: Mode) {
        self.lab.naming = false;
        if matches!(self.mode, Mode::Duel | Mode::Menu) && matches!(mode, Mode::Help | Mode::Lab) {
            self.back = self.mode;
        }
        self.mode = mode;
        self.drag = None;
        self.acc = 0.;
        self.hooks = [false; 2];
        self.jumps = [false; 2];
        self.fires = [false; 2];
        self.test = false;
        if mode == Mode::Lab {
            self.select(self.player, self.arena.miners[self.player].slot);
        }
    }
    fn select(&mut self, i: usize, slot: usize) {
        self.player = i;
        self.slot = slot;
        self.draft = self.bank[i][slot];
        self.message = "";
        self.range.shots.clear();
        self.range.damage = 0;
        self.range.hits = 0;
        self.lab.undo = None;
        self.range.miners[0].delay = 0.;
    }
    fn controls(&mut self, k: &Input, p: (i32, i32)) {
        use Key::*;
        if self.mode == Mode::Menu {
            self.menu_input(k, p);
            return;
        }
        if self.mode == Mode::Lab && self.type_name(k) {
            return;
        }
        let click = |x, y, w| k.pointer_pressed() && inside(p, x, y, w, 16);
        if self.mode == Mode::Duel && (k.pressed(Escape) || click(6, 5, 64)) {
            self.change(Mode::Menu);
            return;
        }
        #[cfg(target_arch = "wasm32")]
        if self.mode == Mode::Duel && k.pressed(KeyU) {
            self.open_room();
            return;
        }
        if k.pressed(KeyB) || self.mode == Mode::Duel && click(208, 5, 96) {
            self.change(if self.mode == Mode::Lab {
                self.back
            } else {
                Mode::Lab
            });
            return;
        }
        if self.mode == Mode::Lab {
            self.lab_input(k, p);
            return;
        }
        if k.pressed(KeyC) || self.mode == Mode::Help && click(160, 62, 192) {
            self.classic = !self.classic;
            self.change(self.mode);
            return;
        }
        if k.pressed(KeyH)
            || k.pressed(Slash)
            || self.mode == Mode::Duel && click(460, 5, 46)
            || self.mode == Mode::Help && (click(199, 226, 114) || k.pressed(Escape))
        {
            self.change(if self.mode == Mode::Help {
                self.back
            } else {
                Mode::Help
            });
            return;
        }
        if self.mode != Mode::Duel {
            return;
        }
        if k.pressed(Enter) && self.arena.winner.is_some()
            || k.pressed(KeyV)
            || (!self.classic && k.pressed(KeyR))
        {
            self.seed = self.seed.wrapping_add(7919);
            let slots = self.arena.miners.each_ref().map(|m| m.slot);
            self.arena = Arena::new(self.seed, false);
            for (m, slot) in self.arena.miners.iter_mut().zip(slots) {
                m.slot = slot;
            }
        }
        self.capture(k, false);
    }
    fn capture(&mut self, k: &Input, remote: bool) -> i32 {
        for (i, [left, right, _, _, jump, fire, change, hook, _, _, _]) in
            self.bindings().into_iter().enumerate()
        {
            let modifier = self.classic && k.down(change);
            self.hooks[i] |= k.pressed(hook) || modifier && k.pressed(jump);
            self.jumps[i] |= !modifier && k.pressed(jump);
            self.fires[i] |= k.pressed(fire);
            let delta = if modifier {
                k.pressed(right) as i32 - k.pressed(left) as i32
            } else {
                (!self.classic && k.pressed(change)) as i32
            };
            if remote {
                return delta;
            }
            let m = &mut self.arena.miners[i];
            m.slot = (m.slot as i32 + delta).rem_euclid(5) as usize;
        }
        0
    }
    fn bindings(&self) -> [[Key; 11]; 2] {
        use Key::*;
        if self.classic {
            [
                [
                    KeyD,
                    KeyG,
                    KeyR,
                    KeyF,
                    AltLeft,
                    ControlLeft,
                    ShiftLeft,
                    KeyQ,
                    KeyT,
                    KeyZ,
                    KeyX,
                ],
                [
                    ArrowLeft,
                    ArrowRight,
                    ArrowUp,
                    ArrowDown,
                    ShiftRight,
                    ControlRight,
                    AltRight,
                    KeyO,
                    KeyL,
                    KeyN,
                    KeyM,
                ],
            ]
        } else {
            [
                [
                    KeyA, KeyD, KeyW, KeyS, Space, KeyF, KeyE, KeyQ, KeyG, KeyZ, KeyX,
                ],
                [
                    ArrowLeft, ArrowRight, ArrowUp, ArrowDown, KeyJ, KeyK, KeyI, KeyO, KeyL, KeyN,
                    KeyM,
                ],
            ]
        }
    }
    fn simulate(&mut self, k: &Input, p: (i32, i32)) {
        use Key::*;
        if self.mode == Mode::Lab {
            if self.lab.moving {
                self.lab.time += DT;
                self.range.miners[1].pos = point(
                    341. + 25. * (self.lab.time * 2.).sin(),
                    196. + 13. * (self.lab.time * 3.).cos(),
                );
            }
            let fire = !self.lab.naming
                && (self.test
                    || k.down(Space)
                    || k.pointer_down()
                        && (inside(p, 273, 201, 105, 16) || inside(p, 273, 93, 215, 91))
                        && self.drag.is_none());
            self.range.tick(
                [
                    Keys {
                        fire,
                        ..Keys::default()
                    },
                    Keys::default(),
                ],
                [self.draft; 2],
            );
            self.test = false;
            return;
        }
        let keys = self.take_keys(k);
        let guns = std::array::from_fn(|i| self.bank[i][self.arena.miners[i].slot]);
        self.arena.tick(keys, guns);
    }
    fn take_keys(&mut self, k: &Input) -> [Keys; 2] {
        let axis = |a, b| i32::from(k.down(b)) as f32 - i32::from(k.down(a)) as f32;
        let bindings = self.bindings();
        let keys = std::array::from_fn(|i| {
            let [left, right, up, down, _, fire, change, _, dig, short, long] = bindings[i];
            let modifier = self.classic && k.down(change);
            Keys {
                walk: if modifier { 0. } else { axis(left, right) },
                aim: if modifier { 0. } else { axis(up, down) },
                jump: self.jumps[i],
                fire: k.down(fire) || self.fires[i],
                dig: k.down(dig) || self.classic && !modifier && k.down(left) && k.down(right),
                hook: self.hooks[i],
                reel: if modifier {
                    axis(up, down)
                } else {
                    axis(short, long)
                },
            }
        });
        self.hooks = [false; 2];
        self.jumps = [false; 2];
        self.fires = [false; 2];
        keys
    }
    fn help(&mut self) {
        let s = &mut self.screen;
        s.rect(61, 38, 390, 220, INK);
        s.rect(63, 40, 386, 216, 0x251a13);
        s.center(256, 47, "BURROW   /   CONTROLS", GOLD);
        s.button(
            160,
            62,
            192,
            if self.classic {
                "C  CONTROLS  CLASSIC"
            } else {
                "C  CONTROLS  MODERN"
            },
            true,
        );
        let rows = if self.classic {
            [
                ("MOVE / SWING", "D G", "LEFT RIGHT"),
                ("AIM", "R F", "UP DOWN"),
                ("JUMP / RELEASE", "LEFT ALT", "RIGHT SHIFT"),
                ("SHOOT", "LEFT CTRL", "RIGHT CTRL"),
                ("DIG", "D + G", "LEFT + RIGHT"),
                ("CHANGE", "LEFT SHIFT", "RIGHT ALT"),
                ("SWAP GUN", "CHANGE + D G", "CHANGE + LEFT RIGHT"),
                ("THROW ROPE", "CHANGE + JUMP", "CHANGE + JUMP"),
                ("REEL IN / OUT", "CHANGE + R F", "CHANGE + UP DOWN"),
            ]
        } else {
            [
                ("MOVE / SWING", "A D", "LEFT RIGHT"),
                ("AIM", "W S", "UP DOWN"),
                ("JUMP / RELEASE", "SPACE", "J"),
                ("SHOOT", "F", "K"),
                ("DIG", "G", "L"),
                ("SWAP GUN", "E", "I"),
                ("THROW / DROP", "Q", "O"),
                ("REEL IN / OUT", "Z X", "N M"),
                ("", "", ""),
            ]
        };
        for (i, (a, b, c)) in std::iter::once(("ACTION", "P1", "P2"))
            .chain(rows)
            .enumerate()
        {
            let y = 85 + i as i32 * 12;
            s.label(79, y, a, WHITE);
            s.label(196, y, b, TEAM[0]);
            s.label(301, y, c, TEAM[1]);
        }
        s.center(256, 211, "ONLINE USES P1 KEYS    V NEW LOCAL CAVE", MUTED);
        s.button(199, 226, 114, "BACK", true);
    }
}
#[test]
fn classic_rope_controls_and_release() {
    use Key::*;
    let mut game = Burrow::new();
    game.change(Mode::Duel);
    let mut input = Input::default();
    let mut frame = |game: &mut Burrow, events: &[(Key, bool)]| {
        input.begin_frame();
        for &(key, down) in events {
            input.key_event(key, down);
        }
        game.controls(&input, (0, 0));
        game.simulate(&input, (0, 0));
    };
    frame(&mut game, &[(KeyC, true)]);
    game.arena.map.cells.fill(0);
    game.arena.map.cells[..(140 * cave::W) as usize].fill(1);
    for m in &mut game.arena.miners {
        m.pos.y = 197.;
        m.angle = -1.56;
    }
    frame(
        &mut game,
        &[
            (ShiftLeft, true),
            (AltLeft, true),
            (AltRight, true),
            (ShiftRight, true),
        ],
    );
    assert!(game
        .arena
        .miners
        .iter()
        .all(|m| m.rope.unwrap().length == 0.));
    for _ in 0..24 {
        frame(&mut game, &[]);
    }
    let length = game.arena.miners[0].rope.unwrap().length;
    assert!(length > 40.);
    frame(
        &mut game,
        &[(AltLeft, false), (KeyR, true), (ArrowDown, true)],
    );
    for _ in 0..28 {
        frame(&mut game, &[]);
    }
    assert!(game.arena.miners[0].rope.unwrap().length < length);
    assert!(game.arena.miners[0].pos.y < 190.);
    assert!(game.arena.miners[1].rope.unwrap().length > length);
    frame(
        &mut game,
        &[(ShiftLeft, false), (KeyR, false), (KeyG, true)],
    );
    for _ in 0..12 {
        frame(&mut game, &[]);
    }
    let vx = game.arena.miners[0].vel.x;
    assert!(vx > 10.);
    game.arena.map.cells.fill(0);
    frame(&mut game, &[(AltLeft, true), (KeyG, false)]);
    assert!(game.arena.miners.iter().all(|m| m.rope.is_none()));
    assert!(game.arena.miners[0].vel.x > vx * 0.95);
}
impl Game for Burrow {
    fn boot(&mut self, ctx: &mut Context) {
        let id = ctx
            .gfx
            .create_texture(WIDTH as u32, HEIGHT as u32, &self.screen.data)
            .expect("framebuffer");
        self.tex = ctx.gfx.pin(id);
    }
    fn update(&mut self, ctx: &mut Context) {
        let [w, h] = ctx.fb_size;
        let scale = (w / WIDTH as f32).min(h / HEIGHT as f32).max(0.001);
        let [mx, my] = ctx.input.cursor_px();
        let p = (
            ((mx - w * 0.5) / scale + 256.) as i32,
            ((my - h * 0.5) / scale + 160.) as i32,
        );
        #[cfg(target_arch = "wasm32")]
        if self.net.is_some() {
            self.play_online(ctx.input, p);
        } else {
            self.controls(ctx.input, p);
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.controls(ctx.input, p);
        #[cfg(target_arch = "wasm32")]
        let local = self.net.is_none();
        #[cfg(not(target_arch = "wasm32"))]
        let local = true;
        if local && matches!(self.mode, Mode::Lab | Mode::Duel) {
            self.acc += ctx.dt.min(0.1)
                * if self.mode == Mode::Lab && self.lab.slow {
                    0.25
                } else {
                    1.
                };
            while self.acc >= DT {
                self.acc -= DT;
                self.simulate(ctx.input, p);
            }
        }
        #[cfg(target_arch = "wasm32")]
        let viewer = self.net.as_ref().and_then(online::Session::viewer);
        #[cfg(not(target_arch = "wasm32"))]
        let viewer = None;
        if self.mode == Mode::Menu
            || matches!(self.mode, Mode::Help | Mode::Lab) && self.back == Mode::Menu
        {
            self.menu.draw(&mut self.screen, ctx.dt);
        } else {
            self.screen
                .duel(&self.arena, &self.bank, self.classic, viewer);
        }
        match self.mode {
            Mode::Help => self.help(),
            Mode::Lab => self.workshop(),
            _ => {}
        }
        let id = self.tex.as_ref().unwrap().id();
        ctx.gfx
            .update_texture(id, &self.screen.data)
            .expect("upload");
        *ctx.camera = Camera {
            projection: Projection::Orthographic {
                height: h.max(1.) / scale,
                near: 0.1,
                far: 100.,
            },
            ..Default::default()
        };
        ctx.scene
            .push(Sprite::new(id, Vec3::ZERO, [WIDTH as f32, HEIGHT as f32]));
    }
}
