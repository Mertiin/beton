//! JSON scene snapshot for editor save / load.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::core::math::Vec3;
use crate::core::render::TextureId;
use crate::core::scene::Sprite;

use super::game_object::{GameObject, GameObjectId};
use super::name::Name;
use super::registry::ComponentRegistry;
use super::world::World;

// Retain plugin data even when the defining plugin is unavailable.
struct Unregistered(HashMap<String, Value>);

/// Portable sprite reference (asset path + draw extras).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SceneSprite {
    /// Path passed to [`crate::Gfx::load_texture`].
    pub path: String,
    /// Optional sprite dimensions independent of the object's bounds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<[f32; 2]>,
    /// Additional rotation relative to the object.
    #[serde(default)]
    pub rotation: f32,
    /// Multiplied with the texel. Default white.
    #[serde(default = "white_color")]
    pub color: [f32; 4],
    /// UV rectangle. Default full texture.
    #[serde(default = "full_uv")]
    pub uv: [f32; 4],
}

fn white_color() -> [f32; 4] {
    [1.0, 1.0, 1.0, 1.0]
}

fn full_uv() -> [f32; 4] {
    [0.0, 0.0, 1.0, 1.0]
}

/// One object in a [`SceneFile`], with parent as an index into `objects`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SceneObject {
    /// Hierarchy label.
    pub name: String,
    /// Parent index in the same file, or `None` for a root.
    pub parent: Option<usize>,
    /// Local position.
    pub pos: [f32; 3],
    /// Local rotation in radians.
    pub rotation: f32,
    /// Local XY scale.
    pub scale: [f32; 2],
    /// Unscaled width / height.
    pub size: [f32; 2],
    /// Game-defined kind.
    #[serde(default)]
    pub tag: u32,
    /// Optional sprite drawn by the session loop.
    #[serde(default)]
    pub sprite: Option<SceneSprite>,
    /// Registered gameplay components keyed by type name (Unity-style).
    #[serde(default)]
    pub components: HashMap<String, Value>,
}

/// Serializable scene graph snapshot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SceneFile {
    /// Objects in file order (parents must refer to earlier-or-any indices; applied in two passes).
    pub objects: Vec<SceneObject>,
}

impl SceneFile {
    /// Capture live objects. `resolve_path` maps a texture id back to an asset path.
    ///
    /// `registry` controls which components are written into each object's bag.
    pub fn from_world(
        world: &World,
        registry: &ComponentRegistry,
        mut resolve_path: impl FnMut(TextureId) -> Option<PathBuf>,
    ) -> Self {
        let mut ids: Vec<GameObjectId> = world.iter().map(|(id, _)| id).collect();
        ids.sort_by_key(|id| (id.0, id.1));

        let index_of: HashMap<GameObjectId, usize> =
            ids.iter().enumerate().map(|(i, id)| (*id, i)).collect();

        let mut objects = Vec::with_capacity(ids.len());
        for id in ids {
            let object = world.get(id).expect("live id");
            let name = world
                .get_component::<Name>(id)
                .map(|n| n.0.clone())
                .unwrap_or_else(|| format!("Object {}", id.0));
            let parent = object.parent.and_then(|p| index_of.get(&p).copied());
            let sprite = object.sprite.as_ref().and_then(|s| {
                let path = resolve_path(s.texture)?;
                Some(SceneSprite {
                    path: path.to_string_lossy().into_owned(),
                    size: (s.size != object.size).then_some(s.size),
                    rotation: s.rotation,
                    color: s.color,
                    uv: s.uv,
                })
            });
            let mut components = registry.capture_all(world, id);
            if let Some(unknown) = world.get_component::<Unregistered>(id) {
                components.extend(unknown.0.clone());
            }
            objects.push(SceneObject {
                name,
                parent,
                pos: [object.pos.x, object.pos.y, object.pos.z],
                rotation: object.rotation,
                scale: object.scale,
                size: object.size,
                tag: object.tag,
                sprite,
                components,
            });
        }
        Self { objects }
    }

    /// Replace `world` contents from this file.
    ///
    /// Failed texture, component or hierarchy resolution leaves the old world intact.
    /// Unregistered component data survives subsequent saves.
    pub fn apply_to_world(
        &self,
        world: &mut World,
        registry: &ComponentRegistry,
        mut load_texture: impl FnMut(&Path) -> Result<TextureId, String>,
    ) -> Result<(), String> {
        let mut staged = world.replacement();
        self.populate(&mut staged, registry, &mut load_texture)?;
        *world = staged;
        Ok(())
    }

    fn populate(
        &self,
        world: &mut World,
        registry: &ComponentRegistry,
        load_texture: &mut impl FnMut(&Path) -> Result<TextureId, String>,
    ) -> Result<(), String> {
        let mut ids = Vec::with_capacity(self.objects.len());
        for obj in &self.objects {
            let sprite = if let Some(s) = &obj.sprite {
                let texture = load_texture(Path::new(&s.path))
                    .map_err(|e| format!("{}: texture {}: {e}", obj.name, s.path))?;
                let mut sprite = Sprite::new(
                    texture,
                    Vec3::new(obj.pos[0], obj.pos[1], obj.pos[2]),
                    s.size.unwrap_or(obj.size),
                );
                sprite.rotation = s.rotation;
                sprite.color = s.color;
                sprite.uv = s.uv;
                Some(sprite)
            } else {
                None
            };
            let id = world.spawn(GameObject {
                pos: Vec3::new(obj.pos[0], obj.pos[1], obj.pos[2]),
                rotation: obj.rotation,
                scale: obj.scale,
                parent: None,
                size: obj.size,
                sprite,
                tag: obj.tag,
            });
            world.insert(id, Name(obj.name.clone()));
            registry
                .apply_all(world, id, &obj.components)
                .map_err(|e| format!("{}: {e}", obj.name))?;
            let unknown: HashMap<_, _> = obj
                .components
                .iter()
                .filter(|(name, _)| registry.get(name).is_none())
                .map(|(name, data)| (name.clone(), data.clone()))
                .collect();
            if !unknown.is_empty() {
                world.insert(id, Unregistered(unknown));
            }
            ids.push(id);
        }
        for (i, obj) in self.objects.iter().enumerate() {
            let Some(parent_idx) = obj.parent else {
                continue;
            };
            if parent_idx >= ids.len() || !world.set_parent(ids[i], Some(ids[parent_idx]), false) {
                return Err(format!("{}: invalid parent {parent_idx}", obj.name));
            }
        }
        Ok(())
    }

    /// JSON encode.
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| e.to_string())
    }

    /// JSON decode.
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| e.to_string())
    }

    /// Write JSON to disk.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = self.to_json()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create_dir {}: {e}", parent.display()))?;
        }
        // A failed write must never truncate the last good scene.
        use std::io::Write;
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut file = std::fs::File::create_new(&temp)
            .map_err(|e| format!("create {}: {e}", temp.display()))?;
        let result = file.write_all(text.as_bytes()).and_then(|_| file.sync_all());
        drop(file);
        result.and_then(|_| std::fs::rename(&temp, path)).map_err(|e| {
            let _ = std::fs::remove_file(&temp);
            format!("save {}: {e}", path.display())
        })
    }

    /// Read JSON from disk.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::object::velocity::Velocity;

    #[test]
    fn staged_load_preserves_data_and_invalidates_old_handles_only_on_success() {
        let reg = ComponentRegistry::with_builtins();
        let mut world = World::new();
        let mut file = SceneFile::from_json(
            r#"{"objects":[{"name":"A","pos":[0,0,0],
            "scale":[1,1],"rotation":0,"size":[1,1],"components":{"Custom":{"x":7}}}]}"#,
        )
        .unwrap();
        let missing = |_: &Path| Err("missing".to_string());
        file.apply_to_world(&mut world, &reg, missing).unwrap();
        let old = world.iter().next().unwrap().0;
        let saved = SceneFile::from_world(&world, &reg, |_| None);
        assert_eq!(saved.objects[0].components["Custom"]["x"], 7);
        file.objects.push(file.objects[0].clone());
        file.objects[1]
            .components
            .insert("Velocity".into(), Value::Null);
        assert!(file.apply_to_world(&mut world, &reg, missing).is_err());
        file.objects[1].components.clear();
        file.objects[1].parent = Some(0);
        file.objects[0].parent = Some(1);
        assert!(file.apply_to_world(&mut world, &reg, missing).is_err());
        file.objects[0].parent = None;
        file.objects[1].sprite = Some(serde_json::from_str(r#"{"path":"missing"}"#).unwrap());
        assert!(file.apply_to_world(&mut world, &reg, missing).is_err());
        assert!(world.get(old).is_some());
        assert_eq!(world.iter().count(), 1);
        saved.apply_to_world(&mut world, &reg, missing).unwrap();
        assert!(world.get(old).is_none());
    }

    #[test]
    fn round_trip_hierarchy_and_velocity_component() {
        let reg = ComponentRegistry::with_builtins();
        let mut world = World::new();
        let root = world.spawn(GameObject {
            pos: Vec3::new(1.0, 2.0, 0.0),
            rotation: 0.5,
            scale: [2.0, 2.0],
            parent: None,
            size: [10.0, 12.0],
            sprite: None,
            tag: 7,
        });
        world.insert(root, Name::from("Root"));
        world.insert(
            root,
            Velocity {
                linear: Vec3::new(1.0, 0.0, 0.0),
                angular: 0.25,
            },
        );
        let child = world.spawn(GameObject {
            pos: Vec3::new(3.0, 0.0, 0.0),
            rotation: 0.0,
            scale: [1.0, 1.0],
            parent: None,
            size: [4.0, 4.0],
            sprite: None,
            tag: 0,
        });
        world.insert(child, Name::from("Child"));
        assert!(world.set_parent(child, Some(root), false));

        let file = SceneFile::from_world(&world, &reg, |_| None);
        assert!(file
            .objects
            .iter()
            .any(|o| o.components.contains_key("Velocity")));
        let json = file.to_json().unwrap();
        let parsed = SceneFile::from_json(&json).unwrap();

        let mut world2 = World::new();
        parsed
            .apply_to_world(&mut world2, &reg, |_| Err("no tex".into()))
            .unwrap();
        let root2 = world2
            .iter()
            .find(|(id, _)| {
                world2
                    .get_component::<Name>(*id)
                    .is_some_and(|n| n.0 == "Root")
            })
            .map(|(id, _)| id)
            .unwrap();
        let vel = world2.get_component::<Velocity>(root2).unwrap();
        assert_eq!(vel.linear.x, 1.0);
        assert_eq!(vel.angular, 0.25);
    }
}
