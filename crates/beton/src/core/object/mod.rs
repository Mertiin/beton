//! Retained game objects, hierarchy, and optional type-keyed components.

mod component;
mod game_object;
mod name;
mod registry;
#[cfg(feature = "physics")]
mod rigid;
mod scene_file;
mod velocity;
mod world;

pub use component::Query;
pub use game_object::{GameObject, GameObjectId};
pub use name::Name;
pub use registry::{ComponentRegistry, ComponentType};
#[cfg(feature = "physics")]
pub use rigid::{step_rigid_bodies, RigidBody};
pub use scene_file::{SceneFile, SceneObject, SceneSprite};
pub use velocity::{integrate_velocities, Velocity};
pub use world::World;
