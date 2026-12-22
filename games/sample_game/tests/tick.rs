use beton::{GameObject, Vec3, World};
use sample_game::{tick, Spin};

#[test]
fn tick_rotates_spin() {
    let mut world = World::new();
    let id = world.spawn(GameObject {
        pos: Vec3::ZERO,
        rotation: 0.0,
        scale: [1.0, 1.0],
        parent: None,
        size: [32.0, 32.0],
        sprite: None,
        tag: 0,
    });
    world.insert(id, Spin { speed: 2.0 });
    tick(&mut world, 0.5);
    assert!((world.get(id).unwrap().rotation - 1.0).abs() < 1e-4);
}
