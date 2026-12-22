use super::*;

// Three signed axes, four action bits, a slot number and a rematch bit.
// The relay repeats held states, but consumes jump, hook and rematch once.
fn pack(k: Keys, slot: usize, again: bool) -> u16 {
    let axis = |v: f32| {
        if v < 0. {
            1
        } else if v > 0. {
            2
        } else {
            0u16
        }
    };
    axis(k.walk)
        | axis(k.aim) << 2
        | axis(k.reel) << 4
        | (k.jump as u16) << 6
        | (k.fire as u16) << 7
        | (k.dig as u16) << 8
        | (k.hook as u16) << 9
        | (slot as u16) << 10
        | (again as u16) << 13
}
fn advance(a: &mut Arena, bank: &Bank, frame: [u16; 2], seed: &mut u64) {
    if a.winner.is_some() && frame.iter().any(|v| v & 8192 != 0) {
        *seed = seed.wrapping_add(7919);
        *a = Arena::new(*seed, false);
    }
    let mut keys = frame.map(|v| {
        let axis = |shift: u32| match (v >> shift) & 3 {
            1 => -1.,
            2 => 1.,
            _ => 0.,
        };
        Keys {
            walk: axis(0),
            aim: axis(2),
            reel: axis(4),
            jump: v & 64 != 0,
            fire: v & 128 != 0,
            dig: v & 256 != 0,
            hook: v & 512 != 0,
        }
    });
    let guns = std::array::from_fn(|i| {
        let slot = ((frame[i] >> 10) & 7).min(4) as usize;
        a.miners[i].slot = slot;
        bank[i][slot]
    });
    for _ in 0..4 {
        a.tick(keys, guns);
        for k in &mut keys {
            k.jump = false;
            k.hook = false;
        }
    }
}
#[cfg(target_arch = "wasm32")]
pub struct Session {
    local: Option<(Arena, Bank)>,
    player: usize,
    slot: usize,
    seed: u64,
}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    fn duelOpen(guns: &str);
    fn duelPoll() -> String;
    fn duelSend(input: u16);
    fn duelLeave();
}
#[cfg(target_arch = "wasm32")]
impl Session {
    pub fn viewer(&self) -> Option<usize> {
        self.local.as_ref().map(|_| self.player)
    }
}
#[cfg(target_arch = "wasm32")]
impl Burrow {
    pub fn open_room(&mut self) {
        self.change(Mode::Menu);
        duelOpen(&serde_json::to_string(&self.bank[0]).unwrap());
        self.net = Some(Session {
            local: None,
            player: 0,
            slot: 0,
            seed: 0,
        });
    }
    pub fn play_online(&mut self, k: &Input, p: (i32, i32)) {
        if k.pointer_pressed() && inside(p, 460, 5, 46, 16) {
            duelLeave();
        }
        for _ in 0..10 {
            let msg = duelPoll();
            let net = self.net.as_mut().unwrap();
            match msg.as_str() {
                "waiting" | "left" => {
                    if let Some((arena, bank)) = net.local.take() {
                        self.arena = arena;
                        self.bank = bank;
                        self.mode = Mode::Menu;
                    }
                    if msg == "left" {
                        self.net = None;
                        self.change(Mode::Menu);
                    }
                    return;
                }
                "" => break,
                _ => {}
            }
            if let Ok(frame) = serde_json::from_str::<[u16; 2]>(&msg) {
                if net.local.is_some() {
                    advance(&mut self.arena, &self.bank, frame, &mut net.seed);
                }
            } else if let Ok((player, seed, bank)) =
                serde_json::from_str::<(usize, u64, Bank)>(&msg)
            {
                net.local = Some((
                    std::mem::replace(&mut self.arena, Arena::new(seed, false)),
                    self.bank,
                ));
                self.bank = decode(&serde_json::to_string(&bank).unwrap());
                self.mode = Mode::Duel;
                net.player = player;
                net.seed = seed;
                net.slot = 0;
            }
        }
        let delta = self.capture(k, true);
        let keys = self.take_keys(k)[0];
        let net = self.net.as_mut().unwrap();
        net.slot = (net.slot as i32 + delta).rem_euclid(5) as usize;
        duelSend(pack(
            keys,
            net.slot,
            self.arena.winner.is_some() && k.pressed(Key::Enter),
        ));
    }
}
#[test]
fn recorded_browser_duel() {
    let raw = match std::env::var_os("BURROW_TEST_REPLAY") {
        Some(path) => std::fs::read_to_string(path).unwrap(),
        None => include_str!("duel-replay.json").to_owned(),
    };
    let data: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let mut seed = data["seed"].as_u64().unwrap();
    assert!((1..=u32::MAX as u64).contains(&seed));
    let mut peer_seed = seed;
    let bank: Bank = serde_json::from_value(data["bank"].clone()).unwrap();
    let bank = decode(&serde_json::to_string(&bank).unwrap());
    let frames = |key: &str| serde_json::from_value::<Vec<[u16; 2]>>(data[key].clone()).unwrap();
    let (host, guest) = (frames("host"), frames("guest"));
    assert!((15..=40).contains(&host.len()));
    assert_eq!(host.len(), guest.len());
    assert!(host.contains(&[2, 1]), "expected simultaneous D and A");
    let mut a = Arena::new(seed, false);
    let mut b = Arena::new(peer_seed, false);
    for (i, (left, right)) in host.into_iter().zip(guest).enumerate() {
        assert_eq!(left, right, "input mismatch at frame {i}");
        advance(&mut a, &bank, left, &mut seed);
        advance(&mut b, &bank, right, &mut peer_seed);
        assert_eq!(seed, peer_seed);
        assert!(a.map.cells == b.map.cells, "terrain mismatch at frame {i}");
        assert_eq!((a.winner, a.hits, a.damage), (b.winner, b.hits, b.damage));
        assert_eq!(a.shots.len(), b.shots.len());
        for (m, n) in a.miners.iter().zip(&b.miners) {
            let state = |p: &Miner| {
                (
                    p.pos.x, p.pos.y, p.vel.x, p.vel.y, p.face, p.angle, p.hp, p.lives, p.kills,
                    p.slot,
                )
            };
            assert_eq!(state(m), state(n), "player mismatch at frame {i}");
        }
        if left == [2, 1] {
            assert_eq!([a.miners[0].face, a.miners[1].face], [1., -1.]);
        }
    }
}

#[test]
fn same_inputs_reproduce_cave_and_weapons() {
    let mut a = Arena::new(72, false);
    let mut b = Arena::new(72, false);
    let bank = [std::array::from_fn(recipe), DEFAULTS];
    for i in 0..150 {
        let f = [
            pack(
                Keys {
                    walk: 1.,
                    fire: true,
                    hook: i == 3,
                    ..Default::default()
                },
                i / 30,
                false,
            ),
            pack(
                Keys {
                    walk: -1.,
                    dig: true,
                    ..Default::default()
                },
                2,
                false,
            ),
        ];
        for arena in [&mut a, &mut b] {
            advance(arena, &bank, f, &mut 72);
        }
    }
    assert_eq!(a.map.cells, b.map.cells);
    assert_eq!(a.miners[0].slot, 4);
    assert_eq!(a.miners[1].slot, 2);
    assert_eq!(a.miners[0].pos.x, b.miners[0].pos.x);
}
