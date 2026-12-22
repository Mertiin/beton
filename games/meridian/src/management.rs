use crate::{chart::*, days};
use meridian::*;
const BASE: u32 = 0x09152a;
const PANEL: u32 = 0x12223c;
const BORDER: u32 = 0x253958;
const TEXT: u32 = 0xdde8f7;
const DIM: u32 = 0x9eb7d5;
const MINT: u32 = 0x5ae2b6;
mod bureau;
mod designer;
pub use designer::Designer;
impl Designer {
    pub fn typing(&mut self, k: &beton::Input, page: usize) -> bool {
        if page != 6 && (page != 4 || self.quick) {
            self.bureau.naming = false
        }
        self.bureau.typing(k, page)
    }
}
const TABS: [&str; 7] = [
    "Map", "Industry", "Research", "Shipyard", "Designer", "Fleet", "Parts",
];

fn bar(s: &mut Screen, x: i32, y: i32, width: i32, amount: i64, total: i64) {
    s.rect(x, y, width, 5, BORDER);
    s.rect(
        x,
        y,
        (i64::from(width) * amount.min(total) / total) as i32,
        5,
        MINT,
    );
}
fn button(s: &mut Screen, x: i32, y: i32, width: i32, label: &str, active: bool) -> bool {
    let over = inside(s.mouse, x, y, width, 31);
    let color = if active {
        MINT
    } else if over {
        0x426283
    } else {
        0x243b59
    };
    s.rect(x, y, width, 31, color);
    s.center(
        x + width / 2,
        y + 7,
        label,
        if active { BASE } else { WHITE },
        1,
    );
    s.click && over
}
fn adjust(s: &mut Screen, x: i32, y: i32, n: i64) -> i8 {
    let minus = button(s, x, y, 30, "-", false);
    s.center(x + 54, y + 6, &n.to_string(), WHITE, 2);
    let plus = button(s, x + 78, y, 30, "+", false);
    plus as i8 - minus as i8
}
pub fn tabs(s: &mut Screen, page: &mut usize) {
    for (i, t) in TABS.iter().enumerate() {
        if button(s, 645 + i as i32 * 68, 1, 67, t, *page == i) {
            *page = i
        }
    }
}
fn metric(s: &mut Screen, i: i32, key: &str, val: String) {
    let x = 294 + i * 192;
    s.rect(x, 131, 182, 58, PANEL);
    s.text(x + 12, 138, key, DIM, 1);
    s.text(x + 12, 161, &val, WHITE, 2);
}
pub fn show(s: &mut Screen, w: &World, page: usize, d: &mut Designer) -> Option<Policy> {
    let e = &w.industry;
    let mut order = None;
    s.rect(274, 76, 1006, 692, BASE);
    s.text(
        294,
        94,
        [
            "",
            "Haven   /   Industrial production",
            "Haven   /   Research programs",
            "Haven   /   Orbital shipyard",
            "Haven   /   Ship designer",
            "Haven   /   Fleet command",
            "Parts and weapons workshop",
        ][page],
        WHITE,
        2,
    );
    s.text(1000, 95, "Solis system     /     Home colony", DIM, 1);
    metric(s, 0, "Available alloy", format!("{} t", w.available()));
    metric(
        s,
        1,
        "Drive metal",
        format!("{} t    +{} / day", e.metal / DAY, e.built[0] * 2),
    );
    metric(s, 2, "Ore in store", format!("{} t", w.raw()));
    metric(
        s,
        3,
        "Factory output",
        format!("{} points / day", e.capacity()),
    );
    metric(
        s,
        4,
        "Idle laboratories",
        format!("{} of {}", e.free_labs(), e.built[2]),
    );
    if matches!(page, 3 | 4) {
        if button(
            s,
            550,
            85,
            152,
            if page == 4 {
                "Class design"
            } else {
                "Fleet yards"
            },
            !d.quick,
        ) {
            d.quick = false
        }
        if button(
            s,
            710,
            85,
            138,
            "Quick freighter",
            d.quick && (page == 4 || !d.stock),
        ) {
            d.quick = true;
            d.stock = false
        }
        if page == 3 && button(s, 855, 85, 140, "Standard", d.quick && d.stock) {
            d.quick = true;
            d.stock = true
        }
    }
    if page == 2 && button(s, 642, 85, 300, "Component projects  /  Designer", false) {
        d.quick = false;
        d.navigate = Some(4)
    }
    if !d.quick && matches!(page, 3 | 4) || matches!(page, 5 | 6) {
        let (command, nav) = d.bureau.show(s, w, page);
        if let Some(p) = nav {
            d.navigate = Some(p);
            d.quick = false
        }
        order = command.map(Policy::Navy);
    } else {
        match page {
            4 => order = d.draw(s, w),
            3 if !d.stock => order = d.yard(s, w),
            1 => {
                let rates = e.rates();
                for (x, name) in [
                    (306, "Construction"),
                    (606, "Built"),
                    (663, "Cost in tonnes"),
                    (818, "Priority"),
                    (942, "Production"),
                    (1124, "Order"),
                ] {
                    s.text(x, 210, name, DIM, 1);
                }
                for (i, &(name, desc, cost, a, m)) in BUILD.iter().enumerate() {
                    let y = 236 + i as i32 * 65;
                    s.rect(294, y, 950, 61, PANEL);
                    s.text(306, y + 9, name, WHITE, 2);
                    s.text(306, y + 34, desc, DIM, 1);
                    s.center(622, y + 19, &e.built[i].to_string(), MINT, 2);
                    s.text(663, y + 11, &format!("{a} alloy"), TEXT, 1);
                    s.text(663, y + 33, &format!("{m} metal"), DIM, 1);
                    let d = adjust(s, 787, y + 15, e.weights[i]);
                    if d != 0 {
                        order = Some(Policy::Weight(i, d))
                    }
                    let rate = rates[i];
                    if let Some(done) = e.work[i] {
                        let eta = if rate == 0 {
                            "Suspended".into()
                        } else {
                            format!("{} / day    {}", rate, days((cost * DAY - done) / rate))
                        };
                        s.text(928, y + 12, &eta, WHITE, 1);
                        bar(s, 928, y + 40, 148, done, cost * DAY);
                        if button(s, 1100, y + 15, 126, "Cancel", false) {
                            order = Some(Policy::Cancel(i))
                        }
                    } else if let Some(short) = w.shortage(a, m) {
                        s.text(925, y + 20, &short, GOLD, 1);
                    } else {
                        s.text(928, y + 21, &format!("{cost} points"), DIM, 1);
                        if button(s, 1100, y + 15, 126, "Build", true) {
                            order = Some(Policy::Build(i))
                        }
                    }
                }
                if let Some(b) = e.navy.batch {
                    let rate = e.capacity() - rates.iter().sum::<i64>();
                    s.text(296,571,&format!("{} x{}    /    Priority 3    /    {} points per day    /    {} remaining",b.part.label(),b.count,rate,days((b.left+rate-1)/rate)),MINT,1);
                } else {
                    s.text(296,571,"Factory output follows priority. Use Designer to prefabricate certified components.",DIM,1);
                }
                s.rect(294, 607, 950, 65, PANEL);
                s.text(307,617,&format!("Refinery     {} t ore / day     |     2 t ore yields 1 t alloy     |     First 400 t reserved for the yard",w.industry.refine()),TEXT,1);
                s.text(307,642,&format!("Depot     {} t camp fuel     /     {} propellant     |     Fuel plants produce {} t and {} propellant per day",w.depot_fuel,w.depot_prop/DAY,e.built[4]*2,e.built[4]*175),MINT,1);
            }
            2 => {
                for (x, name) in [
                    (308, "Project"),
                    (679, "Labs"),
                    (817, "Research progress"),
                    (1100, "Time remaining"),
                ] {
                    s.text(x, 208, name, DIM, 1);
                }
                for (i, &(name, desc, cost)) in TECH.iter().enumerate() {
                    let y = 238 + i as i32 * 88;
                    s.rect(294, y, 950, 82, PANEL);
                    s.text(310, y + 14, name, WHITE, 2);
                    s.text(310, y + 44, desc, DIM, 1);
                    if !e.done(i) {
                        let d = adjust(s, 643, y + 24, e.labs[i]);
                        if d != 0 {
                            order = Some(Policy::Labs(i, d))
                        }
                    }
                    let rate = e.research_rate(i);
                    s.text(
                        817,
                        y + 16,
                        &format!("{} / {} RP      +{} / day", e.research[i] / DAY, cost, rate),
                        TEXT,
                        1,
                    );
                    bar(s, 817, y + 52, 215, e.research[i], cost * DAY);
                    let label = if e.done(i) {
                        "Complete".into()
                    } else if rate == 0 {
                        "Unassigned".into()
                    } else {
                        days((cost * DAY - e.research[i]) / rate)
                    };
                    s.text(1100, y + 29, &label, if e.done(i) { MINT } else { GOLD }, 2);
                }
                s.text(298,611,"Each assigned lab contributes 5 research points per day. Reassigning labs keeps progress. Completed projects release their labs.",TEXT,1);
                s.text(298,641,"Build additional laboratories in Industry. New technology takes effect at the instant research finishes.",MINT,1);
            }
            _ => {
                s.rect(294, 216, 950, 135, PANEL);
                s.text(
                    314,
                    233,
                    "Slipway 01    /    Commercial freighters",
                    WHITE,
                    2,
                );
                if !w.launched {
                    s.text(
                        314,
                        268,
                        &format!(
                            "First freighter    /    {} of 400 t alloy reserved",
                            w.alloy().min(400)
                        ),
                        TEXT,
                        1,
                    );
                    bar(s, 314, 303, 500, w.alloy(), 400);
                    s.text(
                        880,
                        264,
                        if w.alloy() >= 400 {
                            "Final assembly"
                        } else {
                            "Awaiting refined alloy"
                        },
                        GOLD,
                        2,
                    );
                } else if e.registry.building.is_some() {
                    s.text(
                        314,
                        269,
                        "Slipway occupied    /    See Custom fleet for progress",
                        GOLD,
                        1,
                    );
                } else if e.yard > 0 {
                    s.text(
                        314,
                        269,
                        &format!("Building Lumen shuttle    /    {} remaining", days(e.yard)),
                        TEXT,
                        1,
                    );
                    bar(s, 314, 303, 500, HULL_TIME - e.yard, HULL_TIME);
                } else {
                    s.text(314,267,&format!("New ore shuttle     /     200 t alloy    +    {} t drive metal     /     12 days",e.hull_metal()),TEXT,1);
                    if let Some(msg) = w.shortage(200, e.hull_metal()) {
                        s.text(314, 303, &msg, GOLD, 1);
                    } else if button(s, 958, 263, 250, "Build shuttle", true) {
                        order = Some(Policy::Hull)
                    }
                }
                s.rect(294, 372, 950, 192, PANEL);
                s.text(314, 391, "Lumen    /    Automated ore service", WHITE, 2);
                s.text(
                    314,
                    428,
                    &format!(
                        "Commissioned ships    {}      /      In transit    {}",
                        e.extra + w.launched as i64,
                        e.convoy
                    ),
                    TEXT,
                    1,
                );
                s.text(
                    314,
                    461,
                    if w.surveyed {
                        "Survey complete"
                    } else {
                        "Survey required    /    Press S to start"
                    },
                    GOLD,
                    1,
                );
                if w.surveyed {
                    s.text(
                        314,
                        495,
                        &format!("Recoverable deposit    {} t", e.lumen),
                        TEXT,
                        1,
                    );
                }
                if let Some(t) = e.delivery {
                    s.text(
                        854,
                        425,
                        &format!("Next shipment    {} t", (165 * e.convoy).min(e.lumen)),
                        MINT,
                        2,
                    );
                    s.text(
                        854,
                        462,
                        &format!("Arrival in {}", days(t - w.now)),
                        WHITE,
                        1,
                    );
                } else if e.lumen == 0 {
                    s.text(854, 425, "Deposit exhausted", GOLD, 1);
                } else if w.launched && w.surveyed {
                    if button(s, 936, 434, 270, "Open Lumen route", true) {
                        order = Some(Policy::Link)
                    }
                } else {
                    s.text(854, 439, "Requires a survey and a freighter", DIM, 1);
                }
                s.text(298,602,"The first hull launches automatically after 400 t of alloy and two days of assembly. Send it to Lumen after surveying the moon.",TEXT,1);
                s.text(298,635,"Each ship delivers 165 t of ore every 11 days. Additional shuttles join on the next departure.",MINT,1);
            }
        }
    }
    s.rect(294, 691, 950, 1, BORDER);
    for (i, (time, msg)) in w.log.iter().rev().take(3).enumerate() {
        let y = 700 + i as i32 * 20;
        s.text(296, y, &crate::stamp(*time), DIM, 1);
        s.text(432, y, msg, TEXT, 1);
    }
    order
}
