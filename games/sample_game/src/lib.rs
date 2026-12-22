//! Minimal game plugin for the beton editor hot-reload demo.

use beton::{ComponentRegistry, Context};
use serde::{Deserialize, Serialize};

/// Rotate the object every frame while Play is active.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Spin {
    /// Radians per second.
    pub speed: f32,
}

impl Default for Spin {
    fn default() -> Self {
        Self { speed: 1.5 }
    }
}

/// Simple health values for inspector demos.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Health {
    pub hp: f32,
    pub max: f32,
}

impl Default for Health {
    fn default() -> Self {
        Self { hp: 100.0, max: 100.0 }
    }
}

fn register(registry: &mut ComponentRegistry) {
    registry.register_serde::<Spin>("Spin");
    registry.register_serde::<Health>("Health");
}

/// Apply Spin to every matching object (also used by the plugin `update`).
pub fn tick(world: &mut beton::World, dt: f32) {
    world.each::<(Spin,)>(|_id, object, (spin,)| {
        object.rotation += spin.speed * dt;
    });
}

fn update(ctx: &mut Context<'_>) {
    tick(ctx.world, ctx.dt);
}

beton::export_plugin!(register, update);
