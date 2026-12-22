//! Worm match. Hotseat, or online via lobby (`WORMS_LOBBY`) Browse / Host online.
//! LAN: `worms host [PORT]` / `worms connect HOST:PORT`. Dedicated rooms: `worms-dedicated`.
//!
//! A/D or arrows move, W jumps, aim with the mouse, hold Space or LMB to charge and release to fire.
//! Scroll zooms, right/middle-drag pans. Right-click opens the weapon panel; 1–9 also pick.
//! Q skips. R restarts.

use std::env;

use beton::{run, Config};
use worms::{parse_args, Worms};

fn main() {
    let args: Vec<String> = env::args().collect();
    if let Err(err) = run(
        Config {
            title: "worms".into(),
            width: 960,
            height: 540,
            max_fps: Some(60),
        },
        Worms::new(parse_args(&args)),
    ) {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
