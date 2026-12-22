//! A small game engine with a short public API.
//!
//! Depend on this crate from another package, implement [`Game`], and call [`run`].
//!
//! Keyboard codes come from `winit` ([`Key`]). This crate pins the `winit` major version.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod core;
mod plugin;

pub use core::anim::{Animation, SpriteSheet};
pub use core::app::{run, Config, Context, Game, Session};
#[cfg(feature = "automation")]
pub use core::app::FrameInput;
pub use core::audio::{Audio, SoundHandle, SoundId, VoiceId};
pub use core::camera::{Camera, Projection};
pub use core::input::{Input, Key};
pub use core::math::{Mat4, Rng, Vec3};
pub use core::net::{Net, NetEvent, NetRole, PeerId, MAX_PAYLOAD, MAX_PEERS};
pub use core::object::{
    integrate_velocities, ComponentRegistry, ComponentType, GameObject, GameObjectId, Name, Query,
    SceneFile, SceneObject, SceneSprite, Velocity, World,
};
pub use plugin::{PluginVTable, BETON_ABI, PLUGIN_ENTRY};

/// The optional physics simulation changes World's layout across the plugin boundary.
pub const PHYSICS_ENABLED: bool = cfg!(feature = "physics");
pub use core::particles::{step_particles, Particle, Particles, MAX_PARTICLES};
#[cfg(feature = "physics")]
pub use core::object::{step_rigid_bodies, RigidBody};
pub use core::render::{
    Blend, FrameError, Gfx, Renderer, ShaderDesc, ShaderId, TextureHandle, TextureId,
    VertexShader,
};
pub use core::scene::{Font, Scene, Sprite};
pub use core::ui::{Fit, Length, Style, Ui, UiId};
pub use yoga::{Align, FlexDirection, Justify, PositionType};
