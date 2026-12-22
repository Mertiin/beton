//! Opt-in diagnostics. No fields are added to Session or World.
use super::Session;
use crate::{ComponentRegistry, World};
use serde_json::{json, Value};

const MAX_OBJECTS: usize = 64;
const MAX_TYPES: usize = 32;
const MAX_NAME_BYTES: usize = 64;
const MAX_JSON_BYTES: usize = 32768;

impl Session {
    /// Read bounded JSON diagnostics for the current host session.
    ///
    /// The caller supplies its registry. Component indices refer to the sorted
    /// registered names in this response. IDs contain both slot and generation.
    /// Scene is the current draw queue, not a game-defined level identifier.
    /// The elapsed frame interval is clamped by the host, not a simulation tick.
    pub fn inspect_json(&self, registry: &ComponentRegistry) -> String {
        snapshot(
            &self.world,
            registry,
            self.scene.sprites.len(),
            self.time,
            self.frame_elapsed,
            self.fb_size,
            self.booted,
        )
    }
}

fn snapshot(
    world: &World,
    registry: &ComponentRegistry,
    sprites: usize,
    time: f32,
    elapsed: f32,
    size: [f32; 2],
    booted: bool,
) -> String {
    let names = registry.type_names();
    let total_types = names.len();
    let types: Vec<_> = names
        .into_iter()
        .filter(|n| n.len() <= MAX_NAME_BYTES)
        .take(MAX_TYPES)
        .collect();
    let mut objects = world.iter();
    let entities: Vec<Value> = objects
        .by_ref()
        .take(MAX_OBJECTS)
        .map(|(id, _)| {
            let components: Vec<usize> = types
                .iter()
                .enumerate()
                .filter_map(|(i, name)| (registry.get(name)?.has)(world, id).then_some(i))
                .collect();
            json!({"id":[id.0,id.1],"components":components})
        })
        .collect();
    let data = json!({
        "schema_version":1,
        "type_names":types,
        "types_truncated":types.len()!=total_types,
        "entities":entities,
        "entities_truncated":objects.next().is_some(),
        "scene":{"queued_sprites":sprites,"framebuffer":size,"booted":booted},
        "time_seconds":time,"frame_elapsed_seconds":elapsed
    })
    .to_string();
    if data.len() > MAX_JSON_BYTES {
        return r#"{"schema_version":1,"error":"snapshot_too_large"}"#.into();
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GameObject, Vec3, Velocity};

    fn object() -> GameObject {
        GameObject {
            pos: Vec3::ZERO,
            rotation: 0.,
            scale: [1., 1.],
            parent: None,
            size: [1., 1.],
            sprite: None,
            tag: 0,
        }
    }
    fn read(w: &World, r: &ComponentRegistry) -> String {
        snapshot(w, r, 7, 3.0, 0.05, [1200., 720.], true)
    }
    #[test]
    fn stable_read_keeps_components_private_and_unchanged() {
        let mut w = World::new();
        let id = w.spawn(object());
        let v = Velocity {
            linear: Vec3::ZERO,
            angular: 42.5,
        };
        w.insert(id, v);
        let r = ComponentRegistry::with_builtins();
        let before = r.capture_all(&w, id);
        let s = read(&w, &r);
        assert_eq!(s, read(&w, &r));
        assert_eq!(before, r.capture_all(&w, id));
        assert_eq!(w.get_component::<Velocity>(id), Some(&v));
        assert_eq!(w.iter().count(), 1);
        assert!(!s.contains("42.5"));
        let val: Value = serde_json::from_str(&s).unwrap();
        assert_eq!(val["type_names"], json!(["Velocity"]));
        assert_eq!(
            val["entities"][0],
            json!({"id":[id.0,id.1],"components":[0]})
        );
        assert_eq!(val["scene"]["queued_sprites"], 7);
    }
    #[test]
    fn bounded_and_explicit_about_omissions() {
        let mut w = World::new();
        let mut r = ComponentRegistry::new();
        for i in 0..40 {
            r.register_marker::<()>(Box::leak(
                format!("{i:02}{}", "\n".repeat(62)).into_boxed_str(),
            ));
        }
        for _ in 0..65 {
            let id = w.spawn(object());
            w.insert(id, ());
        }
        let s = read(&w, &r);
        assert!(s.len() <= MAX_JSON_BYTES);
        let v: Value = serde_json::from_str(&s).unwrap();
        assert_eq!(v["type_names"].as_array().unwrap().len(), 32);
        assert_eq!(v["entities"].as_array().unwrap().len(), 64);
        assert_eq!(v["types_truncated"], true);
        assert_eq!(v["entities_truncated"], true);
    }
    #[test]
    fn empty_and_despawned_ids_are_absent() {
        let mut w = World::new();
        let id = w.spawn(object());
        w.despawn(id);
        let v: Value = serde_json::from_str(&read(&w, &ComponentRegistry::new())).unwrap();
        assert_eq!(v["entities"], json!([]));
        assert_eq!(v["entities_truncated"], false);
    }
}
