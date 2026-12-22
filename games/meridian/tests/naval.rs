use meridian::*;
fn cmd(w: &mut World, c: Command) -> bool {
    w.order(Order::Manage(Policy::Navy(c)))
}
fn yard(w: &mut World, y: usize, t: Task) {
    let j = w.quote(y, t).unwrap();
    assert!(cmd(w, Command::Yard(y, t)));
    w.advance(j.duration)
}
fn commission(k: usize) -> World {
    let mut w = World::new(false);
    let p = Plan::preset(k);
    let y = p.stats(false).naval as usize;
    assert!(cmd(&mut w, Command::Register(p)));
    assert!(w.quote(y, Task::Build(0)).is_err());
    yard(&mut w, y, Task::Tool(0));
    yard(&mut w, y, Task::Build(0));
    w
}
#[test]
fn all_templates_replay() {
    for i in 0..HULLS.len() {
        let w = commission(i);
        assert_eq!(w.industry.navy.ships.len(), 1);
        assert_eq!(World::load(&w.save()).unwrap(), w)
    }
}
#[test]
fn research_and_unlock() {
    let mut w = World::new(false);
    let mut p = Plan::preset(0);
    p.fit[0].rating = 3;
    assert!(cmd(&mut w, Command::Register(p)));
    assert!(w.quote(0, Task::Tool(0)).is_err());
    let q = p.fit[0].project(0);
    assert!(cmd(&mut w, Command::Research(q)));
    assert_eq!(w.industry.free_labs(), 0);
    assert!(!w.order(Order::Manage(Policy::Labs(0, 1))));
    w.advance(5 * DAY);
    assert!(w.industry.navy.approved(q));
    assert_eq!(w.industry.free_labs(), 6);
    yard(&mut w, 0, Task::Tool(0));
    assert_eq!(World::load(&w.save()).unwrap(), w)
}
#[test]
fn prospector_queue() {
    let mut w = commission(1);
    assert!(!cmd(&mut w, Command::Sail(0, Mission::Mine)));
    assert!(cmd(&mut w, Command::Sail(0, Mission::Survey)));
    assert!(!cmd(&mut w, Command::Group(0, 1)));
    assert!(cmd(&mut w, Command::Queue(0, Mission::Mine)));
    w.advance(35 * DAY);
    assert_eq!(w.industry.navy.ships[0].tons, 100);
    assert_eq!(w.industry.navy.reserves[0], 7900);
    assert_eq!(World::load(&w.save()).unwrap(), w);
}
#[test]
fn combat_and_overhaul() {
    let mut w = commission(3);
    assert!(cmd(&mut w, Command::Sail(0, Mission::Patrol)));
    w.advance(20 * DAY);
    assert!(w.industry.navy.ships[0].ammo < 20);
    assert_eq!(w.industry.navy.victories, 1);
    yard(&mut w, 1, Task::Overhaul(0));
    assert_eq!(w.industry.navy.ships[0].ammo, 20);
    assert_eq!(World::load(&w.save()).unwrap(), w);
}
#[test]
fn hold_fire_and_replay_mid_contact() {
    let mut w = commission(3);
    let r = w.forecast(0, Mission::Patrol).unwrap();
    assert!(cmd(&mut w, Command::Doctrine(0, 3)));
    assert!(cmd(&mut w, Command::Sail(0, Mission::Patrol)));
    w.advance(r.travel + DAY / 2);
    assert_eq!(w.industry.navy.groups[0].contact.unwrap().round, 2);
    assert_eq!(World::load(&w.save()).unwrap(), w);
    w.advance(12 * DAY);
    assert_eq!(w.industry.navy.ships[0].ammo, 20);
    assert_eq!(w.industry.navy.victories, 0);
    assert!(w.industry.navy.ships[0].disabled.is_some());
}
#[test]
fn compatible_refit_locks_ship_until_complete() {
    let mut w = commission(0);
    let mut p = Plan::preset(0);
    p.layers += 1;
    p.tag[..4].copy_from_slice(b"DAWN");
    assert!(cmd(&mut w, Command::Register(p)));
    let t = Task::Refit(0, 1);
    let j = w.quote(0, t).unwrap();
    assert!(cmd(&mut w, Command::Yard(0, t)));
    assert!(!cmd(&mut w, Command::Group(0, 1)));
    w.advance(j.duration - 1);
    assert_eq!(w.industry.navy.ships[0].class, 0);
    w.advance(1);
    assert_eq!(w.industry.navy.ships[0].class, 1);
    assert_eq!(World::load(&w.save()).unwrap(), w);
}
#[test]
fn parallel_slips_and_group_speed() {
    let mut w = World::new(false);
    let mut p = Plan::preset(0);
    p.fit[2].count = 1;
    assert!(cmd(&mut w, Command::Register(p)));
    yard(&mut w, 0, Task::Slip);
    yard(&mut w, 0, Task::Tool(0));
    let mut b = p;
    b.layers = 2;
    assert!(cmd(&mut w, Command::Register(b)));
    for i in 0..2 {
        assert!(cmd(&mut w, Command::Yard(0, Task::Build(i))))
    }
    assert!(!cmd(&mut w, Command::Yard(0, Task::Build(0))));
    assert!(w.order(Order::Survey));
    w.advance(10 * DAY);
    assert!(cmd(&mut w, Command::Group(1, 0)));
    let a = w.forecast(0, Mission::Freight).unwrap();
    assert_eq!(a.speed, b.stats(false).speed);
    assert!(cmd(&mut w, Command::Pace(0, -1)));
    let slow = w.forecast(0, Mission::Freight).unwrap();
    assert!(slow.fuel < a.fuel && slow.duration() > a.duration());
    assert_eq!(World::load(&w.save()).unwrap(), w)
}
#[test]
fn tanker_transfers_and_supplies() {
    let mut w = commission(0);
    assert!(cmd(&mut w, Command::Register(Plan::preset(4))));
    yard(&mut w, 0, Task::Tool(1));
    yard(&mut w, 0, Task::Build(1));
    assert!(w.forecast(0, Mission::Cinder).is_err());
    assert!(cmd(&mut w, Command::Group(1, 0)));
    let r = w.forecast(0, Mission::Cinder).unwrap();
    assert!(r.transfer > 0);
    assert!(cmd(&mut w, Command::Sail(0, Mission::Cinder)));
    assert_eq!(
        w.industry.navy.ships.iter().map(|v| v.fuel).sum::<i64>(),
        r.fuel
    );
    assert!(w.industry.navy.ships[0].fuel <= 540);
    w.advance(r.duration());
    assert_eq!(World::load(&w.save()).unwrap(), w)
}
#[test]
fn shared_factories_credit_exactly_once() {
    let mut w = World::new(false);
    let p = Plan::preset(0);
    let q = p.fit[0].project(0);
    assert!(cmd(&mut w, Command::Register(p)));
    yard(&mut w, 0, Task::Tool(0));
    let base = w.quote(0, Task::Build(0)).unwrap();
    assert!(w.order(Order::Manage(Policy::Build(0))));
    assert!(cmd(&mut w, Command::Fabricate(q, 2)));
    assert_eq!(w.industry.rates()[0], 50);
    w.advance(4 * DAY);
    assert_eq!(w.industry.navy.inventory(q), 2);
    let net = w.quote(0, Task::Build(0)).unwrap();
    assert_eq!(net.alloy + 20, base.alloy);
    assert_eq!(net.metal + 8, base.metal);
    assert!(net.duration < base.duration);
    yard(&mut w, 0, Task::Build(0));
    assert_eq!(w.industry.navy.inventory(q), 0);
    assert_eq!(w.quote(0, Task::Build(0)).unwrap().alloy, base.alloy);
    assert_eq!(World::load(&w.save()).unwrap(), w)
}
#[test]
fn rounds_and_resupply() {
    let mut w = World::new(false);
    let mut p = Plan::preset(3);
    let stock = p.stats(false);
    p.round.payload = 4;
    assert!(p.stats(false).out[13] < stock.out[13]);
    assert!(cmd(&mut w, Command::Register(p)));
    yard(&mut w, 1, Task::Tool(0));
    yard(&mut w, 1, Task::Build(0));
    assert!(cmd(&mut w, Command::Sail(0, Mission::Patrol)));
    w.advance(15 * DAY);
    let v = &w.industry.navy.ships[0];
    let wear = v.wear;
    assert_eq!(v.ammo, p.stats(false).out[13] - 2);
    yard(&mut w, 1, Task::Replenish(0));
    let v = &w.industry.navy.ships[0];
    assert_eq!(wear, v.wear);
    assert_eq!(v.ammo, p.stats(false).out[13]);
    assert_eq!(World::load(&w.save()).unwrap(), w);
}
#[test]
fn jump_survey_and_mine() {
    let mut p = Plan::preset(1);
    p.fit[16].count = 1;
    let mut w = World::new(false);
    assert!(cmd(&mut w, Command::Register(p)));
    yard(&mut w, 0, Task::Tool(0));
    yard(&mut w, 0, Task::Build(0));
    assert!(cmd(&mut w, Command::Sail(0, Mission::Jump)));
    assert!(cmd(&mut w, Command::Queue(0, Mission::Ilex)));
    w.advance(25 * DAY);
    assert_eq!(w.industry.navy.reserves[1], 3900);
    assert_eq!(w.industry.navy.ships[0].tons, 100);
    assert_eq!(World::load(&w.save()).unwrap(), w)
}
#[test]
fn reject_tampered_design_and_bad_orders() {
    let mut w = World::new(false);
    let mut p = Plan::preset(0);
    p.fit[0].size = i64::MAX;
    assert!(!cmd(&mut w, Command::Register(p)));
    assert!(!cmd(
        &mut w,
        Command::Fabricate(
            Project {
                kind: usize::MAX,
                tune: None,
                size: 1,
                rating: 1
            },
            2
        )
    ));
    assert!(!cmd(&mut w, Command::Yard(0, Task::Build(0))));
    assert!(!cmd(&mut w, Command::Sail(6, Mission::Salvage)));
    assert_eq!(w, World::new(false));
}
