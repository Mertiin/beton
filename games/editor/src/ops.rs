//! Pure World mutations used by the editor (unit-tested without GPU / zgui).

use beton::{GameObject, GameObjectId, Name, World};

/// Duplicate `id` (same parent, offset local X). Returns the new id.
pub fn duplicate_object(world: &mut World, id: GameObjectId) -> Option<GameObjectId> {
    let object = world.get(id)?.clone();
    let name = world
        .get_component::<Name>(id)
        .map(|n| format!("{} Copy", n.0))
        .unwrap_or_else(|| "Copy".into());
    let parent = object.parent;
    let mut copy = object;
    copy.parent = None;
    copy.pos.x += 24.0;
    let new_id = world.spawn(copy);
    world.insert(new_id, Name(name));
    if let Some(p) = parent {
        let _ = world.set_parent(new_id, Some(p), false);
    }
    Some(new_id)
}

/// Cascade-despawn `id`. Returns true if it was live.
pub fn delete_object(world: &mut World, id: GameObjectId) -> bool {
    if world.get(id).is_none() {
        return false;
    }
    world.despawn(id);
    true
}

/// Reparent `child` under `parent` (or root). Keeps world pose.
pub fn reparent_object(
    world: &mut World,
    child: GameObjectId,
    parent: Option<GameObjectId>,
) -> bool {
    if world.get(child).is_none() {
        return false;
    }
    if let Some(p) = parent {
        if p == child || world.get(p).is_none() {
            return false;
        }
    }
    world.set_parent(child, parent, true)
}

/// Set the display name component.
pub fn rename_object(world: &mut World, id: GameObjectId, name: &str) -> bool {
    if world.get(id).is_none() {
        return false;
    }
    world.insert(id, Name(name.to_string()));
    true
}

/// Next unique "Object N" style name.
pub fn next_object_name(world: &World) -> String {
    let mut n = 1u32;
    loop {
        let candidate = format!("Object {n}");
        let taken = world.iter().any(|(id, _)| {
            world
                .get_component::<Name>(id)
                .is_some_and(|name| name.0 == candidate)
        });
        if !taken {
            return candidate;
        }
        n += 1;
    }
}

/// Spawn an empty root object at `pos`.
pub fn spawn_empty_at(world: &mut World, name: &str, pos: [f32; 3]) -> GameObjectId {
    let id = world.spawn(GameObject {
        pos: beton::Vec3::new(pos[0], pos[1], pos[2]),
        rotation: 0.0,
        scale: [1.0, 1.0],
        parent: None,
        size: [32.0, 32.0],
        sprite: None,
        tag: 0,
    });
    world.insert(id, Name(name.to_string()));
    id
}

#[cfg(test)]
mod tests {
    use super::*;
    use beton::Vec3;

    fn bare(x: f32, y: f32) -> GameObject {
        GameObject {
            pos: Vec3::new(x, y, 0.0),
            rotation: 0.0,
            scale: [1.0, 1.0],
            parent: None,
            size: [16.0, 16.0],
            sprite: None,
            tag: 0,
        }
    }

    #[test]
    fn duplicate_keeps_parent_and_offsets() {
        let mut world = World::new();
        let root = world.spawn(bare(0.0, 0.0));
        world.insert(root, Name::from("Root"));
        let child = world.spawn(bare(10.0, 0.0));
        world.insert(child, Name::from("Child"));
        assert!(world.set_parent(child, Some(root), false));

        let copy = duplicate_object(&mut world, child).unwrap();
        assert_eq!(world.get(copy).unwrap().parent, Some(root));
        assert_eq!(world.get(copy).unwrap().pos.x, 34.0);
        assert_eq!(world.get_component::<Name>(copy).unwrap().0, "Child Copy");
    }

    #[test]
    fn delete_cascades() {
        let mut world = World::new();
        let root = world.spawn(bare(0.0, 0.0));
        let child = world.spawn(bare(1.0, 0.0));
        assert!(world.set_parent(child, Some(root), false));
        assert!(delete_object(&mut world, root));
        assert!(world.get(root).is_none());
        assert!(world.get(child).is_none());
    }

    #[test]
    fn reparent_bakes_world_pose() {
        let mut world = World::new();
        let a = world.spawn(bare(0.0, 0.0));
        let b = world.spawn(bare(50.0, 0.0));
        let child = world.spawn(bare(10.0, 0.0));
        assert!(world.set_parent(child, Some(a), false));
        let world_before = world.world_pos(child).unwrap();
        assert!(reparent_object(&mut world, child, Some(b)));
        let world_after = world.world_pos(child).unwrap();
        assert!((world_before.x - world_after.x).abs() < 1e-4);
        assert_eq!(world.get(child).unwrap().parent, Some(b));
    }

    #[test]
    fn rename_and_next_name() {
        let mut world = World::new();
        let id = spawn_empty_at(&mut world, "Object 1", [0.0, 0.0, 0.0]);
        assert_eq!(next_object_name(&world), "Object 2");
        assert!(rename_object(&mut world, id, "Hero"));
        assert_eq!(world.get_component::<Name>(id).unwrap().0, "Hero");
    }

    #[test]
    fn scene_roundtrip_preserves_hierarchy() {
        use beton::SceneFile;
        let mut world = World::new();
        let root = spawn_empty_at(&mut world, "Level", [0.0, 0.0, 0.0]);
        let a = spawn_empty_at(&mut world, "Player", [5.0, 0.0, 0.0]);
        let b = spawn_empty_at(&mut world, "Weapon", [1.0, 0.0, 0.0]);
        assert!(reparent_object(&mut world, a, Some(root)));
        assert!(reparent_object(&mut world, b, Some(a)));
        let reg = beton::ComponentRegistry::with_builtins();
        let file = SceneFile::from_world(&world, &reg, |_| None);
        let json = file.to_json().unwrap();
        let parsed = SceneFile::from_json(&json).unwrap();
        let mut world2 = World::new();
        parsed
            .apply_to_world(&mut world2, &reg, |_| Err("no".into()))
            .unwrap();
        assert_eq!(world2.iter().count(), 3);
        let weapon = world2
            .iter()
            .find(|(id, _)| {
                world2
                    .get_component::<Name>(*id)
                    .is_some_and(|n| n.0 == "Weapon")
            })
            .map(|(id, _)| id)
            .unwrap();
        let parent = world2.get(weapon).unwrap().parent.unwrap();
        assert_eq!(world2.get_component::<Name>(parent).unwrap().0, "Player");
    }

    #[test]
    fn project_main_scene_edit_loop() {
        use beton::SceneFile;
        use std::path::PathBuf;

        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("project/scenes/main.scene.json");
        let reg = beton::ComponentRegistry::with_builtins();
        let file = SceneFile::load(&path).expect("load main.scene.json");
        assert!(file.objects.len() >= 3);

        let mut world = World::new();
        file.apply_to_world(&mut world, &reg, |asset| {
            assert!(PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("project")
                .join(asset)
                .is_file());
            Ok(beton::TextureId::from_raw(0))
        })
        .unwrap();
        assert_eq!(world.iter().count(), file.objects.len());

        let hero = world
            .iter()
            .find(|(id, _)| {
                world
                    .get_component::<Name>(*id)
                    .is_some_and(|n| n.0 == "Hero")
            })
            .map(|(id, _)| id)
            .expect("Hero");
        let copy = duplicate_object(&mut world, hero).expect("dup");
        assert!(rename_object(&mut world, copy, "HeroB"));
        let prop = world
            .iter()
            .find(|(id, _)| {
                world
                    .get_component::<Name>(*id)
                    .is_some_and(|n| n.0 == "Prop")
            })
            .map(|(id, _)| id)
            .expect("Prop");
        assert!(reparent_object(&mut world, copy, Some(prop)));
        assert!(delete_object(&mut world, prop));
        assert!(world.get(copy).is_none(), "child deleted with prop");

        let out = SceneFile::from_world(&world, &reg, |_| Some("assets/quad.png".into()));
        let json = out.to_json().unwrap();
        let again = SceneFile::from_json(&json).unwrap();
        assert!(!again.objects.is_empty());
    }
}
