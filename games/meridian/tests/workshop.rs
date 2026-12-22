use meridian::*;
fn issue(w: &mut World, c: Command) -> bool {
    w.order(Order::Manage(Policy::Navy(c)))
}
fn part(kind: usize, name: &str) -> Project {
    let mut tune = Tune::default();
    tune.tag[..name.len()].copy_from_slice(name.as_bytes());
    Project {
        kind,
        size: 1,
        rating: 1,
        tune: Some(tune),
    }
}
#[test]
fn reusable_weapon() {
    let mut w = World::new(false);
    let mut q = part(11, "RAY");
    q.tune.as_mut().unwrap().model = 2;
    assert!(issue(&mut w, Command::Create(q)));
    assert!(!issue(&mut w, Command::Create(q)));
    assert_eq!(World::load(&w.save()).unwrap(), w);
    let mut p = Plan::preset(2);
    q.fit(&mut p);
    assert_eq!(p.fit[11].reach(), 18);
    assert!(issue(&mut w, Command::Register(p)));
    p.layers = 2;
    assert!(issue(&mut w, Command::Register(p)));
    assert!(w.quote(1, Task::Tool(0)).is_err());
    assert!(issue(&mut w, Command::Research(q)));
    w.advance(3 * DAY);
    for id in 0..2 {
        assert!(w.quote(1, Task::Tool(id)).is_ok())
    }
    assert!(issue(&mut w, Command::Fabricate(q, 1)));
    w.advance(2 * DAY);
    assert_eq!(w.industry.navy.inventory(q), 1);
    for task in [Task::Tool(0), Task::Build(0)] {
        assert!(issue(&mut w, Command::Yard(1, task)));
        w.advance(10 * DAY)
    }
    assert_eq!(w.industry.navy.inventory(q), 0);
    assert!(issue(&mut w, Command::Sail(0, Mission::Patrol)));
    w.advance(20 * DAY);
    assert_eq!(World::load(&w.save()).unwrap(), w);
}
#[test]
fn round_and_tube_must_match() {
    let mut w = World::new(false);
    let mut missile = part(MISSILE, "NOVA");
    missile.size = 5;
    let tube = part(12, "SILO");
    let mut p = Plan::preset(3);
    for q in [missile, tube] {
        assert!(issue(&mut w, Command::Create(q)));
        q.fit(&mut p)
    }
    assert!(p.stats(false).oversize);
    assert!(!issue(&mut w, Command::Register(p)));
    let mut big = part(12, "LARGE");
    big.size = 2;
    assert!(issue(&mut w, Command::Create(big)));
    big.fit(&mut p);
    assert!(issue(&mut w, Command::Register(p)));
    for q in [big, missile] {
        assert_eq!(w.industry.navy.missing(&p), Some(q));
        assert!(issue(&mut w, Command::Research(q)));
        w.advance(5 * DAY)
    }
    assert_eq!(w.industry.navy.missing(&p), None);
    assert_eq!(World::load(&w.save()).unwrap(), w);
}
#[test]
fn tuning_changes_ship() {
    let mut p = Plan::preset(0);
    let base = p.stats(false);
    let mut engine = part(0, "WARP");
    engine.tune.as_mut().unwrap().a = 3;
    engine.fit(&mut p);
    let overdrive = p.stats(false);
    assert!(overdrive.speed > base.speed && overdrive.burn > base.burn);
    let mut tank = part(1, "SLIM");
    tank.tune.as_mut().unwrap().b = 4;
    tank.fit(&mut p);
    assert!(p.stats(false).mass < overdrive.mass);
    assert!(!issue(&mut World::new(false), Command::Register(p)));
}
