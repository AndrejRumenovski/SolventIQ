//! Illustrative unit economics. No observed willingness to pay, revenue or customer savings.
//! Values in USD, hours, projects/site/year and shares. See research/market/market_analysis.md.
use anyhow::{ensure, Result};
use serde_json::json;
use std::fs;
const DIR: &str = "research/market";
const ENGINEER: f64 = 90.;
const SCIENTIST: f64 = 125.;
const CUSTOMER: f64 = 85.;
const TRAINING: f64 = 10.;
const FIRST_BUILD: f64 = 1400. * ENGINEER;
const FIRST_VALIDATION: f64 = 160. * SCIENTIST + 150. * 100.;
const STARTUP: f64 = FIRST_BUILD + FIRST_VALIDATION + 15000.;
const ANNUAL_DEV: f64 = 1000. * ENGINEER;
const ANNUAL_VALID: f64 = 220. * SCIENTIST;
const FIXED: f64 = ANNUAL_DEV + ANNUAL_VALID + 22500.;
const FULL: f64 = FIXED + STARTUP / 3.;
const HOURS_LEFT: f64 = 1600. - 1000. - 100.;
fn break_even(total: f64, unit: f64) -> Option<usize> {
    (unit > 0.).then(|| (total / unit).ceil() as usize)
}
#[derive(Clone, Copy)]
struct Inputs {
    fee: f64,
    projects: f64,
    saving: f64,
    support: f64,
    sales: f64,
    win: f64,
    churn: f64,
}
impl Inputs {
    fn check(self) -> Result<Self> {
        ensure!([
            self.fee,
            self.projects,
            self.saving,
            self.support,
            self.sales,
            self.win,
            self.churn
        ]
        .iter()
        .all(|v| v.is_finite() && *v >= 0.));
        ensure!(
            self.win > 0.
                && self.win <= 1.
                && self.churn <= 1.
                && self.projects > 0.
                && self.fee > 0.
                && self.support > 0.
        );
        Ok(self)
    }
    fn sales_hours(self) -> f64 {
        self.sales / self.win
    }
    fn cac(self) -> f64 {
        self.sales_hours() * ENGINEER + 1000.
    }
    fn variable(self) -> f64 {
        self.support * ENGINEER + 600.
    }
    fn contribution(self) -> f64 {
        self.fee - self.variable() - self.churn * self.cac()
    }
    fn capacity(self, replacement: f64) -> usize {
        (HOURS_LEFT / (self.support + replacement * self.sales_hours())).floor() as usize
    }
    fn benefit(self) -> f64 {
        self.projects * self.saving * CUSTOMER
    }
    fn customer_cost(self) -> f64 {
        self.fee + TRAINING * CUSTOMER
    }
    fn roi(self) -> f64 {
        self.benefit() / self.customer_cost() - 1.
    }
}
fn main() -> Result<()> {
    let mut tiers = [0usize; 4];
    for r in csv::Reader::from_path(format!("{DIR}/customer_prospects.csv"))?.records() {
        let r = r?;
        let idx = match &r[0] {
            "A" => 0,
            "B" => 1,
            "C" => 2,
            "D" => 3,
            _ => anyhow::bail!("incorrect prospect tier"),
        };
        tiers[idx] += 1;
    }
    let mut out = csv::Writer::from_path(format!("{DIR}/unit_economics.csv"))?;
    out.write_record([
        "case",
        "fee",
        "projects",
        "hours_saved",
        "annual_dev",
        "annual_validation",
        "fixed_annual",
        "first_build",
        "first_validation",
        "startup_all_in",
        "annual_incl_recovery",
        "cac",
        "support_fulfillment",
        "gross_margin",
        "contribution_net_churn",
        "contribution_margin",
        "operating_break_even",
        "all_in_break_even",
        "retained_capacity",
        "first_year_capacity",
        "new_logo_contribution",
        "benefit_at_site",
        "first_year_site_cost",
        "site_roi",
        "hours_to_break_even_per_project",
        "max_fee_at_zero_roi",
        "max_fee_at_25pct_roi",
        "roster_arr_if_all_abc_buy",
        "annual_surplus_at_capacity",
    ])?;
    let mut stress = csv::Writer::from_path(format!("{DIR}/sensitivity.csv"))?;
    stress.write_record([
        "case",
        "fee",
        "hours_saved",
        "site_roi",
        "contribution",
        "all_in_break_even",
        "retained_capacity",
        "qualified_pool_at_ten_pct_conversion",
        "solo_and_roi25_possible",
    ])?;
    let mut summary = vec![];
    let candidates = tiers[0] + tiers[1] + tiers[2];
    for r in csv::Reader::from_path(format!("{DIR}/assumptions.csv"))?.records() {
        let r = r?;
        let v = r
            .iter()
            .skip(1)
            .map(str::parse::<f64>)
            .collect::<Result<Vec<_>, _>>()?;
        ensure!(v.len() == 7);
        let m = Inputs {
            fee: v[0],
            projects: v[1],
            saving: v[2],
            support: v[3],
            sales: v[4],
            win: v[5],
            churn: v[6],
        }
        .check()?;
        let b = m.benefit();
        let net = m.contribution();
        let cap = m.capacity(m.churn);
        let op = break_even(FIXED, net);
        let be = break_even(FULL, net);
        let hours = m.customer_cost() / (m.projects * CUSTOMER);
        let max_fee = b / 1.25 - TRAINING * CUSTOMER;
        let f = |x: f64| format!("{x:.6}");
        let n = |x: Option<usize>| x.map(|a| a.to_string()).unwrap_or("infeasible".into());
        out.write_record([
            r[0].to_owned(),
            f(m.fee),
            f(m.projects),
            f(m.saving),
            f(ANNUAL_DEV),
            f(ANNUAL_VALID),
            f(FIXED),
            f(FIRST_BUILD),
            f(FIRST_VALIDATION),
            f(STARTUP),
            f(FULL),
            f(m.cac()),
            f(m.variable()),
            f(1. - m.variable() / m.fee),
            f(net),
            f(net / m.fee),
            n(op),
            n(be),
            cap.to_string(),
            m.capacity(1.).to_string(),
            f(m.fee - m.variable() - m.cac()),
            f(b),
            f(m.customer_cost()),
            f(m.roi()),
            f(hours),
            f(b - TRAINING * CUSTOMER),
            f(max_fee),
            f(candidates as f64 * m.fee),
            f(cap as f64 * net - FULL),
        ])?;
        summary.push(json!({"case":r[0],"fee":m.fee,"operating_sites":op,"full_cost_sites":be,"capacity":cap,"roi":m.roi(),"min_solo_fee":if cap>0{Some(FULL/cap as f64+m.variable()+m.churn*m.cac())}else{None},"max_fee_for_roi25":max_fee,"annual_margin_at_capacity":cap as f64*net-FULL}));
        for fee in [6000., 9000., 12000., 18000., 24000.] {
            for saving in [0., 1., 2., 3., 4., 5., 6., 8.] {
                let a = Inputs { fee, saving, ..m };
                let sites = break_even(FULL, a.contribution());
                stress.write_record([
                    r[0].to_owned(),
                    f(fee),
                    f(saving),
                    f(a.roi()),
                    f(a.contribution()),
                    n(sites),
                    cap.to_string(),
                    n(sites.map(|s| 10 * s)),
                    (sites.is_some_and(|s| s <= cap) && a.roi() >= 0.25).to_string(),
                ])?;
            }
        }
    }
    out.flush()?;
    stress.flush()?;
    fs::write(
        format!("{DIR}/economics.json"),
        serde_json::to_string_pretty(
            &json!({"currency":"USD","status":"hypotheses only","ab_priority_roster":tiers[0]+tiers[1],"abc_candidates":candidates,"tiers":tiers,"scenarios":summary}),
        )?,
    )?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn break_even_boundaries() {
        assert_eq!(break_even(100., 50.), Some(2));
        assert_eq!(break_even(101., 50.), Some(3));
        assert_eq!(break_even(100., -1.), None);
        assert_eq!(break_even(100., 0.), None);
    }
    #[test]
    fn scenario_checks() {
        let x = Inputs {
            fee: 12000.,
            projects: 40.,
            saving: 3.,
            support: 24.,
            sales: 15.,
            win: 0.2,
            churn: 0.15,
        };
        assert!(x.check().is_ok());
        assert_eq!(x.benefit(), 10200.);
        assert_eq!(x.cac(), 7750.);
        assert_eq!(x.contribution(), 8077.5);
        assert_eq!(x.capacity(x.churn), 14);
        assert!((x.roi() + 2650. / 12850.).abs() < 1e-12);
        assert!(Inputs { win: 0., ..x }.check().is_err());
        assert!(Inputs {
            projects: f64::NAN,
            ..x
        }
        .check()
        .is_err());
    }
}
