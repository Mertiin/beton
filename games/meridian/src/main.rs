mod chart;
mod management;
mod system;
use beton::{
    run, Camera, Config, Context, Game, Input, Key, Projection, Sprite, TextureHandle, Vec3,
};
use chart::*;
use meridian::*;
use system::*;

fn main() {
    run(
        Config {
            title: "Meridian".into(),
            width: 1280,
            height: 768,
            max_fps: Some(60),
        },
        Meridian::new(false),
    )
    .expect("Meridian");
}

struct Meridian {
    w: World,
    screen: Screen,
    view: View,
    catalog: bool,
    page: usize,
    designer: management::Designer,
    tex: Option<TextureHandle>,
    speed: usize,
    paused: bool,
    limit: bool,
    fraction: f64,
    reset: bool,
    notice: String,
    ttl: f32,
}
const RATES: [i64; 7] = [1, 60, 360, 3600, 36000, 360000, 864000];
fn stamp(t: i64) -> String {
    format!(
        "D{:03} {:02}:{:02}:{:02}",
        t / DAY,
        t / 3600 % 24,
        t / 60 % 60,
        t % 60
    )
}
fn days(t: i64) -> String {
    format!("{:.1} D", t as f64 / DAY as f64)
}
impl Meridian {
    fn new(express: bool) -> Self {
        Self {
            w: World::new(express),
            screen: Screen::new(),
            view: View::new(),
            catalog: false,
            page: 0,
            designer: Default::default(),
            tex: None,
            speed: 3,
            paused: true,
            limit: true,
            fraction: 0.,
            reset: false,
            notice: String::new(),
            ttl: 0.,
        }
    }
    fn frame(&mut self, k: &Input, p: Point, dt: f32) {
        use Key::*;
        self.ttl -= dt;
        let s = &mut self.screen;
        s.mouse = p;
        s.click = k.pointer_pressed() && !self.reset && !self.catalog;
        s.rect(0, 0, WIDTH, HEIGHT, BG);
        let keys = !self.reset && !self.catalog && !self.designer.typing(k, self.page);
        if self.page == 0 {
            self.view.render(s, &self.w, k.pointer_down() && keys);
        }
        if keys && k.pressed(Escape) {
            self.page = 0;
        }
        let v = &mut self.view;
        s.rect(0, 0, WIDTH, 34, GRAY);
        s.text(10, 8, "Meridian   /   Solis", INK, 2);
        if s.button(153, 3, 111, 28, "System bodies", self.catalog) {
            self.page = 0;
            self.catalog = true;
        }
        if s.button(268, 3, 56, 28, "Zoom -", false) {
            self.page = 0;
            v.zoom(0.8);
        }
        if s.button(327, 3, 56, 28, "Zoom +", false) {
            self.page = 0;
            v.zoom(1.25);
        }
        if s.button(386, 3, 81, 28, "Recenter", false) {
            self.page = 0;
            v.home();
        }
        if s.button(473, 3, 54, 28, "Save", false) {
            self.notice = if save(&self.w) {
                "Game saved"
            } else {
                "Save failed"
            }
            .into();
            self.ttl = 3.;
        }
        if s.button(530, 3, 54, 28, "Load", false) {
            self.notice = if let Some(w) = load() {
                self.w = w;
                self.designer = Default::default();
                self.paused = true;
                self.fraction = 0.;
                "Game loaded"
            } else {
                "No saved game"
            }
            .into();
            self.ttl = 3.;
        }
        if s.button(587, 3, 54, 28, "New", false) {
            self.reset = true;
        }
        management::tabs(s, &mut self.page);
        s.text(
            1126,
            8,
            &format!(
                "Day {}   {}",
                self.w.now / DAY,
                &stamp(self.w.now % DAY)[5..]
            ),
            INK,
            2,
        );
        if s.button(
            5,
            38,
            116,
            32,
            if self.paused {
                "Run   [Space]"
            } else {
                "Pause   [Space]"
            },
            !self.paused,
        ) || keys && k.pressed(Space)
        {
            self.paused = !self.paused;
        }
        s.text(136, 46, "Game time / second", WHITE, 1);
        for (i, name) in [
            "1 second",
            "1 minute",
            "6 minutes",
            "1 hour",
            "10 hours",
            "100 hours",
            "10 days",
        ]
        .iter()
        .enumerate()
        {
            if s.button(274 + i as i32 * 104, 38, 101, 32, name, i == self.speed) {
                self.speed = i;
            }
        }
        if keys && k.pressed(Minus) {
            self.speed = self.speed.saturating_sub(1);
        }
        if keys && k.pressed(Equal) {
            self.speed = (self.speed + 1).min(6);
        }
        s.frame(5, 78, 264, 680, EDGE);
        s.rect(6, 79, 262, 24, GRAY);
        if self.page != 0 {
            let w = &self.w;
            s.text(13, 83, "Haven   /   Alloy ledger", INK, 1);
            for (i, (name, n)) in [
                ("Initial stock", 240),
                ("Refined to date", w.alloy()),
                ("First hull allocation", -w.alloy().min(400)),
                ("Other commitments", -w.industry.spent),
                ("Available", w.available()),
            ]
            .iter()
            .enumerate()
            {
                let y = 111 + i as i32 * 26;
                let color = if i == 4 { GREEN } else { WHITE };
                s.text(13, y, name, color, 1);
                s.text(187, y, &format!("{n} t"), color, 1);
            }
        } else {
            s.text(13, 83, "System display", INK, 1);
            s.text(174, 83, &format!("Zoom  {:.0}%", v.scale * 100.), INK, 1);
            for (i, name) in LAYERS.iter().enumerate() {
                let x = 13 + (i % 2) as i32 * 127;
                let y = 112 + (i / 2) as i32 * 23;
                if s.click && inside(p, x, y - 3, 124, 21) {
                    v.layers[i] = !v.layers[i];
                }
                s.rect(x, y, 13, 13, WHITE);
                if v.layers[i] {
                    s.line(x + 2, y + 6, x + 5, y + 10, INK);
                    s.line(x + 5, y + 10, x + 11, y + 2, INK);
                }
                s.text(x + 19, y - 2, name, WHITE, 1);
            }
        }
        let act = if self.w.can_depart() {
            if self.w.class == EXPRESS {
                "Send fuel (low reserve)   F"
            } else {
                "Send fuel to Cinder   F"
            }
        } else {
            match self.w.leg {
                Leg::Outbound => "Recall to Haven   F",
                Leg::Docked => "Depot depleted",
                Leg::Loading => "Loading ore",
                Leg::Unloading => "Transferring ore",
                Leg::Inbound => "Returning to Haven",
            }
        };
        if s.button(13, 466, 246, 28, act, self.w.can_depart()) || keys && k.pressed(KeyF) {
            if self.w.leg == Leg::Outbound {
                self.w.order(Order::Recall);
            } else if self.w.order(Order::Dispatch) && self.w.now == 0 {
                self.paused = false;
            }
        }
        if s.button(
            13,
            498,
            246,
            27,
            if self.w.repeat {
                "Repeat route   On   R"
            } else {
                "Repeat route   Off   R"
            },
            self.w.repeat,
        ) || keys && k.pressed(KeyR)
        {
            self.w.order(Order::Repeat);
        }
        let scan = if self.w.surveyed {
            "Lumen surveyed".into()
        } else if let Some(t) = self.w.scan_due {
            format!("Survey remaining   {}", days(t - self.w.now))
        } else {
            "Survey Lumen   S".into()
        };
        if s.button(13, 529, 246, 27, &scan, false) || keys && k.pressed(KeyS) {
            self.w.order(Order::Survey);
        }
        let requested = RATES[self.speed];
        let margin = self.w.camp_fuel() - self.w.class.transit;
        if self.page != 0
            && s.button(
                13,
                690,
                244,
                27,
                if self.limit {
                    "Cinder time limit   ON"
                } else {
                    "Cinder time limit   OFF"
                },
                self.limit,
            )
        {
            self.limit = !self.limit
        }
        let guard = self.limit
            && requested > 3600
            && self.w.can_depart()
            && margin > 0
            && margin < requested * 5;
        let rate = if guard { 3600 } else { requested };
        if !self.paused {
            self.fraction += dt.clamp(0., 0.25) as f64 * rate as f64;
            let secs = self.fraction.floor() as i64;
            self.fraction -= secs as f64;
            self.w.advance(secs);
        }
        let w = &self.w;
        s.text(
            1020,
            46,
            if self.ttl > 0. {
                &self.notice
            } else if self.paused {
                "Clock paused"
            } else if guard {
                "Safety limit   1 hour / second"
            } else {
                "Real time   /   Running"
            },
            if self.paused || guard { GOLD } else { GREEN },
            2,
        );
        let name = if v.selected < NAMES.len() {
            NAMES[v.selected]
        } else {
            &v.belt[v.selected - NAMES.len()].1
        };
        let info = match v.selected {
            0 => [
                format!("Ore   {} t     Free alloy   {} t", w.raw(), w.available()),
                format!("Propellant   {}", w.depot_prop / DAY),
                format!("Camp fuel in depot   {} t", w.depot_fuel),
            ],
            1 => [
                format!("Ore   {} t     Mines   5", w.ore()),
                format!("Downtime   {}", days(w.downtime())),
                if w.mining_rate() > 0 {
                    format!("Mining   {} t / day", w.mining_rate())
                } else {
                    "Mining stopped".into()
                },
            ],
            2 if w.surveyed => [
                "Rocky moon".into(),
                format!("{} t ore    Access   30%", w.industry.lumen),
                format!("Shuttles active   {}", w.industry.convoy),
            ],
            2 => [
                "Rocky moon".into(),
                "Geology unknown".into(),
                "Assign survey vessel below".into(),
            ],
            3 => [
                "Primary star".into(),
                "Spectral class   G2-V".into(),
                format!("{} belt objects", v.belt.len()),
            ],
            i @ (4 | 5) if w.industry.navy.surveyed[i - 4] => [
                "Geological survey complete".into(),
                format!("Ore remaining   {} t", w.industry.navy.reserves[i - 4]),
                "Mine via Fleet command".into(),
            ],
            i => {
                let (a, b) = if i < NAMES.len() {
                    XY[i]
                } else {
                    v.belt[i - NAMES.len()].0
                };
                [
                    if i < NAMES.len() {
                        "Inner planet"
                    } else {
                        "Belt asteroid"
                    }
                    .into(),
                    format!("Chart position   {} / {}", a, b),
                    "Unsurveyed".into(),
                ]
            }
        };
        s.rect(6, 253, 262, 23, GRAY);
        s.text(
            13,
            256,
            &format!("Body information    /    {}", name),
            INK,
            1,
        );
        for (i, line) in info.iter().enumerate() {
            s.text(14, 283 + 19 * i as i32, line, WHITE, 1);
        }
        s.rect(6, 347, 262, 23, GRAY);
        s.text(
            13,
            350,
            &format!("Fleet orders    /    {}", w.class.name),
            INK,
            1,
        );
        s.text(
            13,
            378,
            &format!(
                "Cargo   {} / {} t      Tank   {}",
                if w.fuel_aboard { 40 } else { w.freight },
                w.class.capacity,
                w.tank()
            ),
            WHITE,
            1,
        );
        let dest = match w.leg {
            Leg::Outbound | Leg::Loading => "Cinder",
            _ => "Haven",
        };
        let eta = if w.leg == Leg::Docked {
            format!("At Haven    /    Transit  {}", days(w.class.transit))
        } else {
            format!("{}   /   ETA  {}", dest, stamp(w.due))
        };
        s.text(13, 399, &eta, CYAN, 1);
        s.text(
            13,
            420,
            &format!("Cinder fuel remaining   {}", days(w.camp_fuel())),
            GOLD,
            1,
        );
        s.text(
            13,
            441,
            &format!(
                "Return reserve   {} / 4000",
                4000 - 2 * w.class.burn * w.class.transit / DAY
            ),
            WHITE,
            1,
        );
        s.rect(6, 567, 262, 23, GRAY);
        s.text(13, 570, "Cinder Run   /   Haven yard", INK, 1);
        s.text(
            13,
            599,
            if w.launched {
                "Freighter launched"
            } else if w.alloy() >= 400 {
                "Final assembly in progress"
            } else {
                "Deliver ore to build a freighter"
            },
            GREEN,
            1,
        );
        s.text(
            13,
            620,
            &format!("Alloy   {} / 400 t", w.alloy().min(400)),
            WHITE,
            1,
        );
        s.frame(13, 644, 246, 8, EDGE);
        s.rect(14, 645, (w.alloy().min(400) * 244 / 400) as i32, 6, GREEN);
        if self.page == 0 {
            s.text(13, 666, "Map key", GOLD, 1);
            for (i, (color, msg)) in [
                (GREEN, "Colony"),
                (CYAN, "Survey site"),
                (GOLD, "Freighter"),
                (0x4444ff, "Minor body"),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 22 + (i % 2) as i32 * 119;
                let y = 698 + (i / 2) as i32 * 26;
                s.circle((x, y), 5, color, true);
                s.text(x + 12, y - 8, msg, WHITE, 1);
            }
        }
        s.rect(276, HEIGHT - 73, 450, 72, BG);
        for (i, (t, m)) in w.log.iter().rev().take(3).enumerate() {
            let y = HEIGHT - 67 + i as i32 * 21;
            s.text(285, y, &stamp(*t), GOLD, 1);
            s.text(404, y, m, WHITE, 1);
        }
        if self.page != 0 {
            if let Some(policy) = management::show(s, w, self.page, &mut self.designer) {
                if !self.w.order(Order::Manage(policy)) {
                    self.notice = "Order unavailable".into();
                    self.ttl = 1.5;
                }
            }
        }
        if let Some(page) = self.designer.navigate.take() {
            self.page = page;
        }
        if self.catalog || self.reset {
            let w = &self.w;
            s.click = !keys && k.pointer_pressed();
            if self.reset {
                s.rect(425, 275, 492, 180, GRAY);
                s.frame(425, 275, 492, 180, WHITE);
                s.text(
                    444,
                    290,
                    "New Cinder Run   /   Select starting freighter",
                    INK,
                    2,
                );
                for (i, msg) in [
                    "Relay A     1,200 t hold     15 days     25% reserve",
                    "Relay B        800 t hold     10 days     12.5% reserve",
                ]
                .iter()
                .enumerate()
                {
                    if s.button(445, 323 + 36 * i as i32, 450, 31, msg, false) {
                        self.w = World::new(i == 1);
                        self.designer = Default::default();
                        self.page = 0;
                        self.paused = true;
                        self.speed = 3;
                        self.limit = true;
                        self.fraction = 0.;
                        self.reset = false;
                        *v = View::new();
                    }
                }
                if s.button(785, 409, 110, 28, "Cancel", false) || k.pressed(Escape) {
                    self.reset = false;
                }
            } else {
                s.rect(350, 202, 797, 333, GRAY);
                s.frame(350, 202, 797, 333, WHITE);
                s.text(367, 216, "System bodies    /    Solis", INK, 2);
                s.rect(363, 253, 770, 27, WHITE);
                for (i, h) in ["Name", "Classification", "Available ore", "Status"]
                    .iter()
                    .enumerate()
                {
                    s.text(372 + 187 * i as i32, 259, h, INK, 1);
                }
                for (i, &n) in NAMES.iter().enumerate() {
                    let y = 281 + i as i32 * 31;
                    let hover = inside(p, 363, y, 770, 30);
                    if hover || v.selected == i {
                        s.rect(363, y, 770, 30, 0xc0d9fa);
                    }
                    let ore = match i {
                        0 => format!("{} t", w.raw()),
                        1 => format!("{} t", w.ore()),
                        2 if w.surveyed => format!("{} t deposit", w.industry.lumen),
                        4 | 5 if w.industry.navy.surveyed[i - 4] => {
                            format!("{} t deposit", w.industry.navy.reserves[i - 4])
                        }
                        _ => "-".into(),
                    };
                    let status = match i {
                        0 => "Homeworld",
                        1 if w.camp_fuel() == 0 => "Offline",
                        1 => "Mining",
                        2 if w.surveyed => "Surveyed",
                        2 if w.scan_due.is_some() => "Scanning",
                        3 => "Primary",
                        4 | 5 if w.industry.navy.surveyed[i - 4] => "Surveyed",
                        _ => "Unknown",
                    };
                    for (j, t) in [
                        n,
                        ["Planet", "Planet", "Moon", "Star", "Planet", "Planet"][i],
                        &ore,
                        status,
                    ]
                    .iter()
                    .enumerate()
                    {
                        s.text(372 + 187 * j as i32, y + 7, t, 0x102e8c, 1);
                    }
                    if hover && s.click {
                        v.selected = i;
                        v.home();
                        self.catalog = false;
                    }
                }
                if s.button(1020, 488, 110, 29, "Close", false) || k.pressed(Escape) {
                    self.catalog = false;
                }
            }
        }
    }
}
impl Game for Meridian {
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
            ((mx - w * 0.5) / scale + 640.) as i32,
            ((my - h * 0.5) / scale + 384.) as i32,
        );
        self.frame(ctx.input, p, ctx.dt);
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

const KEY: &str = "meridian-v1.json";
fn load() -> Option<World> {
    #[cfg(target_arch = "wasm32")]
    let raw = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(KEY).ok().flatten());
    #[cfg(not(target_arch = "wasm32"))]
    let raw = std::env::current_exe()
        .ok()
        .and_then(|p| std::fs::read_to_string(p.with_file_name(KEY)).ok());
    World::load(&raw?)
}
fn save(w: &World) -> bool {
    let raw = w.save();
    #[cfg(target_arch = "wasm32")]
    return web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .is_some_and(|s| s.set_item(KEY, &raw).is_ok());
    #[cfg(not(target_arch = "wasm32"))]
    std::env::current_exe().is_ok_and(|p| std::fs::write(p.with_file_name(KEY), raw).is_ok())
}
