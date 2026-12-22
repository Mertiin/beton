use beton::Rng;
pub const N: usize = 28;
pub const MODES: [&str; 6] = ["CLASSIC", "SEEKER", "BORER", "WAVE", "ROCKET", "BOOMERANG"];
pub type Gun = [i32; N];
pub const FIELDS: [(&str, i32, i32); N] = [
    ("SPEED", 30, 320),
    ("GRAVITY", -100, 300),
    ("BURST", 1, 12),
    ("SPREAD", 0, 160),
    ("BOUNCES", 0, 12),
    ("FUSE MS", 150, 4000),
    ("BLAST", 2, 40),
    ("DAMAGE", 1, 100),
    ("SHARDS", 0, 16),
    ("DELAY MS", 60, 2000),
    ("COLOR", 1, 6),
    ("FLIGHT", 0, 5),
    ("PATTERN", 0, 3),
    ("TRIGGER", 0, 3),
    ("EFFECT", 0, 3),
    ("PUSH", 0, 300),
    ("TRAIL", 0, 3),
    ("SHAPE", 0, 3),
    ("FLIGHT", 0, 5),
    ("SPEED", 30, 280),
    ("FUSE MS", 100, 2000),
    ("DMG PCT", 1, 100),
    ("BOUNCES", 0, 8),
    ("COLOR", 0, 6),
    ("BLAST PCT", 10, 100),
    ("GRAVITY", -100, 300),
    ("NAME A", 0, 1874160),
    ("NAME B", 0, 1874160),
];
pub const COLORS: [u32; 6] = [0xffb435, 0x68edff, 0xd78aff, 0x9cff46, 0xff5570, 0xfff2bd];
pub const NAMES: [&str; 5] = ["CINDER", "RICOCHET", "STARFALL", "MUSHROOM", "DRILL"];
const fn extend(old: [i32; 12]) -> Gun {
    let mut g = [0; N];
    let mut i = 0;
    while i < 12 {
        g[i] = old[i];
        i += 1
    }
    g[15] = 100;
    g[19] = 112;
    g[20] = 360;
    g[21] = 33;
    g[24] = 50;
    g[25] = old[1];
    g
}
pub const DEFAULTS: [Gun; 5] = [
    extend([218, 64, 1, 0, 0, 2100, 21, 55, 0, 550, 1, 0]),
    extend([244, 12, 4, 22, 5, 1450, 7, 17, 0, 430, 2, 0]),
    extend([130, 146, 1, 0, 2, 850, 14, 30, 10, 940, 3, 1]),
    extend([105, -55, 3, 36, 1, 1050, 16, 24, 3, 780, 4, 3]),
    extend([300, 0, 1, 0, 0, 600, 8, 12, 0, 85, 5, 2]),
];
pub fn color(g: Gun) -> u32 {
    COLORS[g[10] as usize - 1]
}
pub fn roll(r: &mut Rng) -> Gun {
    let mut gun =
        FIELDS.map(|(_, lo, hi)| (r.range(lo as f32, (hi + 1) as f32) as i32).clamp(lo, hi));
    gun[2] = gun[2].min(6);
    gun[8] /= 2;
    gun[26] = 0;
    gun[27] = 0;
    gun
}
pub type Bank = [[Gun; 5]; 2];
const KEY: &str = "burrow-v1.json";
pub fn load() -> Bank {
    #[cfg(target_arch = "wasm32")]
    let raw = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(KEY).ok().flatten());
    #[cfg(not(target_arch = "wasm32"))]
    let raw = std::env::current_exe()
        .ok()
        .and_then(|p| std::fs::read_to_string(p.with_file_name(KEY)).ok());
    decode(raw.as_deref().unwrap_or(""))
}
pub fn decode(raw: &str) -> Bank {
    let mut bank = serde_json::from_str::<Bank>(raw)
        .or_else(|_| {
            serde_json::from_str::<[[[i32; 12]; 5]; 2]>(raw).map(|p| p.map(|row| row.map(extend)))
        })
        .unwrap_or([DEFAULTS; 2]);
    for gun in bank.iter_mut().flatten() {
        for (v, (_, lo, hi)) in gun.iter_mut().zip(FIELDS) {
            *v = (*v).clamp(lo, hi);
        }
    }
    bank
}
pub fn save(bank: &Bank) -> bool {
    let raw = serde_json::to_string(bank).unwrap();
    #[cfg(target_arch = "wasm32")]
    return web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .is_some_and(|s| s.set_item(KEY, &raw).is_ok());
    #[cfg(not(target_arch = "wasm32"))]
    std::env::current_exe().is_ok_and(|p| std::fs::write(p.with_file_name(KEY), raw).is_ok())
}
const ABC: &[u8] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
pub fn rename(g: &mut Gun, name: &str) {
    g[26] = 0;
    g[27] = 0;
    for (i, c) in name.bytes().take(8).enumerate() {
        if let Some(v) = ABC.iter().position(|&b| b == c) {
            g[26 + i / 4] += v as i32 * 37i32.pow((i % 4) as u32)
        }
    }
}
pub fn title(g: Gun, slot: usize) -> String {
    if g[26] == 0 && g[27] == 0 {
        return NAMES[slot].into();
    }
    let mut name = String::new();
    for mut code in [g[26], g[27]] {
        for _ in 0..4 {
            name.push(ABC[(code % 37) as usize] as char);
            code /= 37
        }
    }
    name.trim_end().into()
}
pub fn choices(i: usize) -> &'static [&'static str] {
    match i {
        11 | 18 => &MODES,
        12 => &["FAN", "RING", "SPRAY", "TWIN JET"],
        13 => &["IMPACT", "STICKY", "PROXIMITY", "AIRBURST"],
        14 => &["BLAST", "VORTEX", "FREEZE", "SHOVE"],
        16 => &["NONE", "COMET", "RAINBOW", "GLITTER"],
        17 => &["RING", "FORWARD", "FOUNTAIN", "BACKFIRE"],
        10 | 23 => &["INHERIT", "AMBER", "ICE", "VIOLET", "LIME", "ROSE", "CREAM"],
        _ => &[],
    }
}
pub const RECIPES: [(&str, &str); 6] = [
    ("BEEHIVE", "HOMING SWARM FROM A STICKY POD"),
    ("FROST", "ICE FAN SLOWS THE OTHER MINER"),
    ("DISCO", "RAINBOW WAVES AND BOUNCING STARS"),
    ("SINKHOLE", "TUNNEL SHOT PULLS MINERS IN"),
    ("POPCORN", "LOBS A FOUNTAIN OF MINI ROCKETS"),
    ("KICKBACK", "RETURNING SHOTS WITH HUGE SHOVE"),
];
pub fn recipe(i: usize) -> Gun {
    let mut g = DEFAULTS[0];
    let settings: &[(usize, i32)] = match i {
        0 => &[
            (0, 155),
            (1, 45),
            (5, 760),
            (6, 10),
            (7, 12),
            (8, 8),
            (10, 1),
            (13, 1),
            (18, 1),
            (19, 130),
            (20, 1050),
            (21, 60),
            (25, 0),
            (16, 1),
        ],
        1 => &[
            (0, 260),
            (1, 0),
            (2, 5),
            (3, 24),
            (4, 1),
            (6, 8),
            (7, 9),
            (10, 2),
            (14, 2),
            (16, 3),
        ],
        2 => &[
            (0, 160),
            (1, 0),
            (2, 8),
            (4, 3),
            (5, 650),
            (6, 8),
            (7, 7),
            (8, 4),
            (9, 800),
            (10, 3),
            (11, 3),
            (12, 1),
            (16, 2),
            (22, 2),
            (20, 650),
        ],
        3 => &[
            (1, 0),
            (5, 600),
            (6, 27),
            (7, 28),
            (10, 3),
            (11, 2),
            (14, 1),
            (15, 210),
            (16, 1),
        ],
        4 => &[
            (0, 135),
            (1, 70),
            (5, 700),
            (6, 12),
            (7, 20),
            (8, 9),
            (9, 850),
            (13, 3),
            (16, 1),
            (17, 2),
            (18, 4),
            (19, 65),
            (20, 650),
            (23, 5),
            (25, 270),
        ],
        _ => &[
            (0, 230),
            (1, 0),
            (2, 2),
            (3, 18),
            (4, 2),
            (5, 1300),
            (6, 18),
            (7, 15),
            (10, 4),
            (11, 5),
            (14, 3),
            (15, 250),
            (16, 2),
        ],
    };
    for &(k, v) in settings {
        g[k] = v
    }
    rename(&mut g, RECIPES[i].0);
    g
}
#[test]
fn old_loadouts_and_named_recipes_roundtrip() {
    let old = DEFAULTS.map(|g| <[i32; 12]>::try_from(&g[..12]).unwrap());
    assert_eq!(
        decode(&serde_json::to_string(&[old; 2]).unwrap()),
        [DEFAULTS; 2]
    );
    for (i, (name, _)) in RECIPES.iter().enumerate() {
        let g = recipe(i);
        assert_eq!(title(g, 0), *name);
        let bank = [[g; 5]; 2];
        assert_eq!(decode(&serde_json::to_string(&bank).unwrap()), bank);
    }
}
