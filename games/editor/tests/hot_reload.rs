//! Integration: load sample_game dylib, apply Spin, reload, values survive.
//!
//! Intentionally does **not** link `sample_game` as an rlib — loading the same
//! crate as both a static lib and a cdylib in one process is fragile on Windows.

use std::path::PathBuf;
use editor::hot::{plugin_build, HOST_PROFILE};

use beton::{SceneFile, SceneObject, World};
use editor::hot::{copy_for_load, find_cdylib, load_plugin, registry_with_plugin};
use serde_json::json;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn build_sample_game() {
    let status = plugin_build("sample_game", HOST_PROFILE)
        .current_dir(workspace_root())
        .status()
        .expect("spawn cargo");
    assert!(status.success(), "sample_game build failed");
}

fn target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| workspace_root().join("target"))
}

#[test]
fn plugin_dll_registers_and_reload_keeps_spin_json() {
    build_sample_game();
    let dll = find_cdylib(&target_dir(), "sample_game", HOST_PROFILE).expect("sample_game dll");

    let plugin = {
        let path = copy_for_load(&dll).expect("copy");
        load_plugin(&path).unwrap_or_else(|e| panic!("load1 {e}"))
    };
    assert_eq!(plugin.abi(), beton::BETON_ABI);

    let registry = registry_with_plugin(Some(&plugin));
    assert!(registry.get("Spin").is_some());
    assert!(registry.get("Health").is_some());

    let mut world = World::new();
    let scene = SceneFile {
        objects: vec![SceneObject {
            name: "Spinner".into(),
            parent: None,
            pos: [0.0, 0.0, 0.0],
            rotation: 0.0,
            scale: [1.0, 1.0],
            size: [32.0, 32.0],
            tag: 0,
            sprite: None,
            components: [("Spin".into(), json!({ "speed": 2.0 }))]
                .into_iter()
                .collect(),
        }],
    };
    scene
        .apply_to_world(&mut world, &registry, |_| Err("no textures".into()))
        .expect("apply scene");

    let id = world
        .iter()
        .find(|(oid, _)| {
            world
                .get_component::<beton::Name>(*oid)
                .is_some_and(|n| n.0 == "Spinner")
        })
        .map(|(oid, _)| oid)
        .expect("spinner");

    let before = {
        let ty = registry.get("Spin").expect("Spin");
        (ty.capture)(&world, id).expect("spin present")
    };
    assert_eq!(before["speed"], 2.0);

    let speed = before["speed"].as_f64().unwrap() as f32;
    world.get_mut(id).unwrap().rotation += speed * 0.5;
    assert!((world.get(id).unwrap().rotation - 1.0).abs() < 1e-4);

    let snapshot = SceneFile::from_world(&world, &registry, |_| None);

    world.drop_all_components();
    drop(registry);
    drop(plugin);

    let plugin2 = {
        let path = copy_for_load(&dll).expect("copy2");
        load_plugin(&path).unwrap_or_else(|e| panic!("load2 {e}"))
    };
    let registry2 = registry_with_plugin(Some(&plugin2));
    world.clear();
    snapshot
        .apply_to_world(&mut world, &registry2, |_| Err("no textures".into()))
        .expect("reapply");

    let id2 = world
        .iter()
        .find(|(oid, _)| {
            world
                .get_component::<beton::Name>(*oid)
                .is_some_and(|n| n.0 == "Spinner")
        })
        .map(|(oid, _)| oid)
        .expect("spinner after reload");
    let after = {
        let ty = registry2.get("Spin").expect("Spin2");
        (ty.capture)(&world, id2).expect("spin after reload")
    };
    assert_eq!(after["speed"], 2.0);

    world.drop_all_components();
    drop(registry2);
    drop(plugin2);
}
