// Illustrations in USD. Benefits exclude all assay, rework and failure savings.
fn main() {
    println!("offer,fee,campaigns,adoption_h,onboard_h,support_h,sales_h,annual_replacement,usage,net_hours,benefit,adoption_cost,buyer_cap,acquisition,annual_variable,provider_floor,contribution,margin,break_even,capacity,first_year_capacity,overlap,fee_fits");
    for (name, fee, n, adopt, onboard, support, sales, repeat) in [
        ("desktop", 600., 12., 3., 1., 2., 2., true),
        ("team", 3000., 50., 8., 4., 9., 7., true),
        ("site", 9000., 100., 16., 12., 20., 15., true),
        ("standard_site", 4500., 80., 6., 3., 6., 5., true),
        ("pilot", 2500., 6., 8., 6., 10., 6., false),
        ("analysis", 1800., 1., 3., 2., 9., 3., false),
        ("maintenance", 1200., 45., 3., 1., 5., 3., true),
        ("calibration", 12000., 90., 24., 32., 50., 18., true),
    ] {
        for &replacement in if repeat { &[0.15, 0.35][..] } else { &[1.][..] } {
            for usage in [0.5, 1.] {
                for net in [0., 0.5, 1., 2., 3., 5.] {
                    let benefit = n * usage * net * 85.;
                    let burden = adopt * 85.;
                    let cap = benefit / 1.25 - burden;
                    let acquisition = sales * 90. + 300.;
                    let hours: f64 = support + replacement * (onboard + sales);
                    let variable =
                        100. + support * 90. + replacement * (acquisition + onboard * 90.);
                    let annual = 140000. + 176000. / 3.;
                    let capacity = (600. / hours).floor();
                    let ramp = (600. / (onboard + sales + support)).floor();
                    let floor = annual / capacity + variable;
                    let gain = fee - variable;
                    let count = if gain > 0. {
                        (annual / gain).ceil().to_string()
                    } else {
                        "never".into()
                    };
                    let fit = cap >= fee && fee >= floor;
                    let overlap = cap >= floor;
                    println!("{name},{fee},{n},{adopt},{onboard},{support},{sales},{replacement},{usage},{net},{benefit:.2},{burden:.2},{cap:.2},{acquisition:.2},{variable:.2},{floor:.2},{gain:.2},{:.5},{count},{capacity},{ramp},{overlap},{fit}",gain/fee)
                }
            }
        }
    }
}
