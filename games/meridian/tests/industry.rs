use meridian::*;
#[test]
fn suspended_job_and_research_keep_progress() {
    let mut w = World::new(false);
    issue(&mut w, Policy::Build(4));
    issue(&mut w, Policy::Labs(2, 1));
    w.advance(DAY);
    issue(&mut w, Policy::Labs(2, -1));
    for _ in 0..2 {
        issue(&mut w, Policy::Weight(4, -1));
    }
    w.advance(12 * DAY);
    assert_eq!(w.industry.work[4], Some(100 * DAY));
    assert_eq!(w.industry.research[2], 5 * DAY);
    issue(&mut w, Policy::Weight(4, 1));
    w.advance(5 * DAY);
    assert_eq!(w.industry.built[4], 1);
    assert_eq!(w.depot_fuel, 80);
    w.advance(DAY);
    assert_eq!(w.depot_fuel, 82);
}
fn issue(w: &mut World, p: Policy) {
    assert!(w.order(Order::Manage(p)))
}
#[test]
fn parallel_and_reallocate() {
    let mut w = World::new(false);
    issue(&mut w, Policy::Build(0));
    issue(&mut w, Policy::Build(2));
    assert_eq!(w.industry.rates(), [60, 0, 40, 0, 0]);
    w.advance(DAY * 5);
    assert_eq!(w.industry.built[0], 2);
    assert_eq!(w.industry.work[2], Some(200 * DAY));
    w.advance(DAY * 2);
    assert_eq!(w.industry.built[2], 7);
    assert_eq!(w.industry.free_labs(), 7);
    // 100 starting - 15 construction + 10 from one mine + 8 from two.
    assert_eq!(w.industry.metal, 103 * DAY);
}
#[test]
fn shortages_and_refunds() {
    let mut w = World::new(false);
    issue(&mut w, Policy::Build(4));
    issue(&mut w, Policy::Build(1));
    issue(&mut w, Policy::Build(3));
    assert!(!w.order(Order::Manage(Policy::Build(2))));
    issue(&mut w, Policy::Cancel(4));
    issue(&mut w, Policy::Build(2));
    assert_eq!(w.available(), 50);
    assert!(!w.order(Order::Manage(Policy::Build(800))));
}
#[test]
fn science_and_supply() {
    let mut w = World::new(false);
    assert!(!w.order(Order::Manage(Policy::Link)));
    for _ in 0..6 {
        issue(&mut w, Policy::Labs(0, 1));
    }
    assert!(!w.order(Order::Manage(Policy::Labs(1, 1))));
    issue(&mut w, Policy::Build(4));
    for o in [Order::Dispatch, Order::Survey, Order::Repeat] {
        assert!(w.order(o))
    }
    let mut slow = w.clone();
    w.advance(40 * DAY);
    assert!(w.launched);
    assert_eq!(w.industry.refine(), 125);
    assert_eq!(w.industry.free_labs(), 6);
    issue(&mut w, Policy::Link);
    issue(&mut w, Policy::Hull);
    w.advance(23 * DAY);
    assert_eq!(w.industry.extra, 1);
    assert_eq!(w.industry.lumen, 24000 - 330);
    assert_eq!(World::load(&w.save()), Some(w.clone()));
    w.advance(40 * DAY);
    assert!(w.repeat);
    assert_eq!(w.industry.lumen, 24000 - 330 - 3 * 330);
    for count in [40, 103] {
        while slow.now < count * DAY {
            slow.advance(733.min(count * DAY - slow.now));
        }
        if count == 40 {
            issue(&mut slow, Policy::Link);
            issue(&mut slow, Policy::Hull);
        }
    }
    assert_eq!(slow, w);
}
