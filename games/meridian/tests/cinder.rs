use meridian::*;
#[test]
fn continuous_and_replayed() {
    for (b, launch, blocked, depot) in [(false, 41, 93, 1000), (true, 31, 63, 0)] {
        let mut w = World::new(b);
        for o in [Order::Repeat, Order::Dispatch, Order::Survey] {
            assert!(w.order(o))
        }
        let mut fast = w.clone();
        w.advance(launch * DAY - 1);
        assert!(!w.launched);
        w.advance(1);
        assert!(w.launched && w.surveyed);
        w.advance((blocked - launch) * DAY);
        assert!(!w.can_depart());
        assert_eq!(w.depot_prop, depot * DAY);
        fast.advance(blocked * DAY);
        assert_eq!(fast, w);
        let mut small = World::new(b);
        for o in [Order::Repeat, Order::Dispatch, Order::Survey] {
            small.order(o);
        }
        while small.now < w.now {
            small.advance(571.min(w.now - small.now));
        }
        assert_eq!(small, w);
        assert_eq!(World::load(&w.save()), Some(w));
    }
}
#[test]
fn late_or_just_in_time() {
    for d in [3, 5] {
        let mut w = World::new(false);
        w.advance(d * DAY);
        w.order(Order::Dispatch);
        w.advance(9 * DAY);
        let mut copy = World::load(&w.save()).unwrap();
        copy.advance(6 * DAY);
        assert_eq!(copy.downtime(), (d - 3) * DAY);
        assert_eq!(copy.camp_fuel(), 40 * DAY);
        assert_eq!(copy.log.iter().any(|(_, s)| s.contains("offline")), d == 5);
    }
}
#[test]
fn diversion_retains_cargo() {
    let mut w = World::new(false);
    w.order(Order::Dispatch);
    w.advance(4 * DAY);
    w.order(Order::Recall);
    w.advance(4 * DAY);
    assert_eq!(w.tank(), 3200);
    assert!(w.fuel_aboard);
    w.order(Order::Dispatch);
    w.advance(7 * DAY);
    assert_eq!(w.camp_fuel(), 3 * DAY);
    w.advance(8 * DAY);
    assert_eq!(w.camp_fuel(), 40 * DAY);
    assert_eq!(w.depot_fuel, 80);
}
