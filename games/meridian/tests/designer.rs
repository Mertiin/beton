use meridian::*;
fn issue(w: &mut World, p: Policy) -> bool {
    w.order(Order::Manage(p))
}
#[test]
fn build_reload_and_deliver() {
    let mut w = World::new(false);
    let drive = Part {
        kind: 0,
        size: 4,
        rating: 3,
    };
    assert!(issue(&mut w, Policy::Part(drive)));
    let b = Blueprint {
        parts: [3, 1, 2],
        counts: [1, 1, 2],
    };
    assert!(issue(&mut w, Policy::Class(b)));
    let r = &w.industry.registry;
    let a = r.class(0, false);
    assert!(a.speed > r.specs(Blueprint::default(), false).unwrap().speed);
    assert!(r.class(0, true).metal < a.metal);
    assert!(issue(&mut w, Policy::Construct(0)));
    assert!(!issue(&mut w, Policy::Construct(0)));
    assert_eq!(w.available(), 240 - a.alloy);
    assert_eq!(w.industry.metal, (100 - a.metal) * DAY);
    w.advance(a.time - 1);
    assert_eq!(World::load(&w.save()).unwrap(), w);
    assert!(w.industry.registry.fleet.is_empty());
    w.advance(1);
    assert!(!issue(&mut w, Policy::Service(0)));
    assert!(w.order(Order::Survey));
    w.advance(SCAN);
    assert!(issue(&mut w, Policy::Service(0)));
    assert_eq!(w.depot_prop, (7000 - a.fuel) * DAY);
    w.advance(a.cycle);
    assert_eq!(w.raw(), a.cargo);
    assert!(issue(&mut w, Policy::Service(0)));
    w.advance(a.cycle);
    assert_eq!(w.industry.lumen, 24000 - 2 * a.cargo);
    assert_eq!(w.industry.registry.fleet[0].due, None);
    assert_eq!(World::load(&w.save()).unwrap(), w);
}
#[test]
fn reject_bad_fit_and_unfunded_repeat() {
    let mut w = World::new(false);
    assert!(!issue(
        &mut w,
        Policy::Part(Part {
            kind: 99,
            size: 1,
            rating: 1
        })
    ));
    for b in [
        Blueprint {
            parts: [1, 1, 2],
            ..Default::default()
        },
        Blueprint {
            counts: [1, 1, 6],
            ..Default::default()
        },
        Blueprint {
            counts: [1, 0, 1],
            ..Default::default()
        },
    ] {
        assert!(!issue(&mut w, Policy::Class(b)));
    }
    assert!(issue(&mut w, Policy::Class(Blueprint::default())));
    assert!(issue(&mut w, Policy::Construct(0)));
    w.advance(12 * DAY);
    let before = w.clone();
    assert!(!issue(&mut w, Policy::Construct(0)));
    assert_eq!(before, w);
}
