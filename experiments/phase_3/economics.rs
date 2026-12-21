//! Sensitivity only. Same capacity envelope for all offers. No assay savings.
fn main() {
    println!("offer,projects_per_account,net_hours,price,onboard_h,support_h,sales_h,benefit,ceiling_roi25,contribution,margin,capacity,break_even,provider_floor_at_capacity");
    for (offer, n, price, onboard, support, sales) in [
        ("desktop", 12., 1650., 4., 6., 15.),
        ("site", 40., 12000., 10., 24., 75.),
        ("paid_evaluation", 1., 3500., 6., 24., 12.),
        ("analysis_service", 1., 1000., 2., 6., 3.),
        ("calibration", 60., 18000., 16., 60., 75.),
        ("enterprise", 120., 30000., 40., 90., 120.),
        ("review_site", 80., 9000., 6., 12., 30.),
    ] {
        let repeat = matches!(offer, "paid_evaluation" | "analysis_service");
        let replacement = if repeat { 1. } else { 0.15 };
        let cac = sales * 90. + 1000.;
        let variable = support * 90. + 600. + replacement * cac;
        let full = 140000. + 176000. / 3.;
        let seats = (500.0_f64 / (support + replacement * sales)).floor();
        let cost = price - variable;
        let needed = if cost > 0. {
            (full / cost).ceil().to_string()
        } else {
            "NA".into()
        };
        let floor = variable + full / seats;
        for h in [0., 1., 3., 5.] {
            let benefit = n * h * 85.;
            let ceiling = benefit / 1.25 - onboard * 85.;
            println!("{offer},{n},{h},{price},{onboard},{support},{sales},{benefit},{ceiling},{cost},{},{seats},{needed},{floor}",cost/price);
        }
    }
}
