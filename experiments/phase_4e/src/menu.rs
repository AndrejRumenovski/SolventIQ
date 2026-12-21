use super::*;
use crate::eval::ci;
#[derive(Clone, Copy)]
struct Candidate {
    id: usize,
    group: usize,
    h: f64,
    c: f64,
    mass: f64,
    p: f64,
    truth: f64,
    spread: f64,
}
fn recovery(h: f64, c: f64) -> Option<f64> {
    (h > 0. && h < 1. && c > 0. && c < 1.).then(|| (1. - c / (1. - c) * (1. - h) / h).max(0.))
}
pub fn run() -> Result<()> {
    let mut menus = Map::<usize, Vec<Candidate>>::new();
    for r in rows(&format!("{RAW}/final/menus.csv"))? {
        let f = |i: usize| r[i].parse::<f64>().unwrap();
        let c = Candidate {
            id: r[2].parse()?,
            group: r[1].parse()?,
            h: f(8),
            c: f(6),
            mass: f(9),
            p: f(13),
            truth: f(12),
            spread: (f(10) - f(11)).abs(),
        };
        ensure!((c.truth - recovery(c.h, 10f64.powf(c.c)).unwrap()).abs() < 1e-9);
        menus.entry(r[0].parse()?).or_default().push(c);
    }
    let mut w = csv::Writer::from_path(format!("{OUT}/menus.csv"))?;
    let mut trace = csv::Writer::from_path(format!("{TRACE}/menus.csv"))?;
    trace.write_record(
        "policy,k,scenario,pad,menu,g,first,second,chosen,valid,feasible,hit,loss,demand_regret"
            .split(','),
    )?;
    w.write_record("policy,k,scenario,pad,checks,selected,failed,valid,feasible,hits,conditional_loss,conditional_excess,invalid_rate,il,iu,retention,rl,ru,hit_delta,hl,hu".split(','))?;
    for k in 1..=2 {
        for (tag, dh, dc) in [
            ("exact", 0., 0.),
            ("optimistic", 0.05, -0.05),
            ("adverse", -0.05, 0.05),
            ("common", 0.05, 0.05),
            ("unit_error", 0., -std::f64::consts::LOG10_2),
        ] {
            for pad in [0., 0.025, 0.05] {
                let mut control = Map::new();
                for arm in [
                    "highest",
                    "adaptive",
                    "gross",
                    "random",
                    "first",
                    "spread",
                    "compromise",
                ] {
                    let mut risk = vec![];
                    let mut keep = vec![];
                    let mut delta = vec![];
                    let mut loss = vec![];
                    let mut excess = vec![];
                    let (mut yes, mut feasible, mut hits) = (0, 0, 0);
                    for (&id, v) in &menus {
                        let best = v.iter().map(|r| r.truth).fold(0., f64::max);
                        let min = v
                            .iter()
                            .filter(|r| r.truth >= 0.75)
                            .map(|r| r.mass / r.truth)
                            .fold(f64::INFINITY, f64::min);
                        let ok = best >= 0.75;
                        feasible += usize::from(ok);
                        let checked = |r: &Candidate| -> Option<f64> {
                            if r.h * 10f64.powf(dh + pad) >= 1. {
                                return None;
                            }
                            recovery(r.h * 10f64.powf(dh - pad), 10f64.powf(r.c + dc + pad))
                                .filter(|x| *x >= 0.75)
                        };
                        let key = |r: &Candidate| match arm {
                            "gross" => r.mass / r.p.max(1e-12),
                            "spread" => -r.spread,
                            "random" => (r.id as u64).wrapping_mul(11400714819323198485) as f64,
                            "first" => 0.,
                            "compromise" => -r.p + 0.01 * r.mass.ln(),
                            _ => -r.p,
                        };
                        let mut a = v.clone();
                        a.sort_by(|x, y| key(x).total_cmp(&key(y)));
                        let first = checked(&a[0]);
                        if arm == "adaptive" && k == 2 && first.is_some() {
                            let score = |r: &Candidate| r.p + 0.25 * r.spread.min(1.);
                            a[1..].sort_by(|x, y| score(y).total_cmp(&score(x)));
                        }
                        let pick = a[..k]
                            .iter()
                            .rev()
                            .filter_map(|x| checked(x).map(|v| (x, v)))
                            .max_by(|a, b| a.1.total_cmp(&b.1))
                            .map(|a| a.0);
                        let valid = pick.is_some_and(|r| r.truth >= 0.75);
                        let hit = pick.is_some_and(|r| r.truth == best);
                        let g = v[0].group;
                        if arm == "highest" {
                            control.insert(id, hit);
                        }
                        risk.push((
                            g,
                            f64::from(pick.is_some() && !valid),
                            f64::from(pick.is_some()),
                        ));
                        keep.push((g, f64::from(valid), f64::from(ok)));
                        delta.push((g, f64::from(hit) - f64::from(control[&id]), 1.));
                        hits += usize::from(hit);
                        yes += usize::from(pick.is_some());
                        let l = pick.filter(|_| valid).map(|r| best - r.truth);
                        let cost = pick.filter(|_| valid).map(|r| r.mass / r.truth - min);
                        loss.extend(l);
                        excess.extend(cost);
                        trace.serialize((
                            arm,
                            k,
                            tag,
                            pad,
                            id,
                            g,
                            a[0].id,
                            (k == 2).then_some(a[1].id),
                            pick.map(|r| r.id),
                            valid,
                            ok,
                            hit,
                            l,
                            cost,
                        ))?;
                    }
                    w.serialize((
                        arm,
                        k,
                        tag,
                        pad,
                        k * menus.len(),
                        yes,
                        yes - loss.len(),
                        loss.len(),
                        feasible,
                        hits,
                        avg(&loss),
                        avg(&excess),
                        ci(&risk),
                        ci(&keep),
                        ci(&delta),
                    ))?;
                }
            }
        }
    }
    Ok(())
}
