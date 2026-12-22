//! Named component types for scene save / load and editor Add Component menus.
//!
//! Games register their Rust component types once. The editor and [`SceneFile`]
//! only know type names + JSON — same idea as Unity's serialized MonoBehaviours,
//! without locking the tool to one genre.

use std::collections::HashMap;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use super::game_object::GameObjectId;
use super::world::World;

/// One registered component kind.
#[derive(Clone)]
pub struct ComponentType {
    /// Stable type id written into `.scene.json` (e.g. `"Velocity"`).
    pub name: &'static str,
    /// Default JSON when the editor adds a fresh instance.
    pub default_value: fn() -> Value,
    /// Write JSON onto a live object.
    pub apply: fn(&mut World, GameObjectId, &Value) -> Result<(), String>,
    /// Read JSON from a live object, if present.
    pub capture: fn(&World, GameObjectId) -> Option<Value>,
    /// Drop the component.
    pub remove: fn(&mut World, GameObjectId),
    /// Whether the object currently has this component.
    pub has: fn(&World, GameObjectId) -> bool,
}

/// Lookup table of editor / scene component types.
#[derive(Clone, Default)]
pub struct ComponentRegistry {
    types: HashMap<&'static str, ComponentType>,
}

impl ComponentRegistry {
    /// Empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a serde component under a stable name.
    pub fn register_serde<T>(&mut self, name: &'static str)
    where
        T: Serialize + DeserializeOwned + Default + Clone + 'static,
    {
        let entry = ComponentType {
            name,
            default_value: || serde_json::to_value(T::default()).unwrap_or(Value::Null),
            apply: |world, id, value| {
                let parsed: T =
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
                world.insert(id, parsed);
                Ok(())
            },
            capture: |world, id| {
                world
                    .get_component::<T>(id)
                    .and_then(|c| serde_json::to_value(c).ok())
            },
            remove: |world, id| {
                let _ = world.remove_component::<T>(id);
            },
            has: |world, id| world.get_component::<T>(id).is_some(),
        };
        self.types.insert(name, entry);
    }

    /// Register a zero-sized marker component (JSON `null` / empty object).
    pub fn register_marker<T>(&mut self, name: &'static str)
    where
        T: Default + Clone + 'static,
    {
        let entry = ComponentType {
            name,
            default_value: || Value::Object(Default::default()),
            apply: |world, id, _value| {
                world.insert(id, T::default());
                Ok(())
            },
            capture: |world, id| {
                world
                    .get_component::<T>(id)
                    .map(|_| Value::Object(Default::default()))
            },
            remove: |world, id| {
                let _ = world.remove_component::<T>(id);
            },
            has: |world, id| world.get_component::<T>(id).is_some(),
        };
        self.types.insert(name, entry);
    }

    /// All registered type names, sorted.
    pub fn type_names(&self) -> Vec<&'static str> {
        let mut names: Vec<_> = self.types.keys().copied().collect();
        names.sort_unstable();
        names
    }

    /// Borrow a registered type.
    pub fn get(&self, name: &str) -> Option<&ComponentType> {
        self.types.get(name)
    }

    /// Capture every registered component present on `id`.
    pub fn capture_all(&self, world: &World, id: GameObjectId) -> HashMap<String, Value> {
        let mut out = HashMap::new();
        for (name, ty) in &self.types {
            if let Some(value) = (ty.capture)(world, id) {
                out.insert((*name).to_string(), value);
            }
        }
        out
    }

    /// Apply a bag of named component JSON blobs onto `id`.
    pub fn apply_all(
        &self,
        world: &mut World,
        id: GameObjectId,
        components: &HashMap<String, Value>,
    ) -> Result<(), String> {
        for (name, value) in components {
            let Some(ty) = self.types.get(name.as_str()) else {
                // Unknown types are skipped so older editors can open newer scenes.
                continue;
            };
            (ty.apply)(world, id, value)?;
        }
        Ok(())
    }

    /// Engine built-ins useful in any game (extend with your own types).
    pub fn with_builtins() -> Self {
        let mut reg = Self::new();
        reg.register_serde::<crate::core::object::velocity::Velocity>("Velocity");
        reg
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::math::Vec3;
    use crate::core::object::game_object::GameObject;
    use crate::core::object::velocity::Velocity;

    #[test]
    fn register_capture_apply_velocity() {
        let reg = ComponentRegistry::with_builtins();
        let mut world = World::new();
        let id = world.spawn(GameObject {
            pos: Vec3::ZERO,
            rotation: 0.0,
            scale: [1.0, 1.0],
            parent: None,
            size: [1.0, 1.0],
            sprite: None,
            tag: 0,
        });
        let json = serde_json::json!({
            "linear": [3.0, 0.0, 0.0],
            "angular": 0.5
        });
        (reg.get("Velocity").unwrap().apply)(&mut world, id, &json).unwrap();
        let bag = reg.capture_all(&world, id);
        assert!(bag.contains_key("Velocity"));
        let v = world.get_component::<Velocity>(id).unwrap();
        assert_eq!(v.linear.x, 3.0);
        assert_eq!(v.angular, 0.5);
    }
}
