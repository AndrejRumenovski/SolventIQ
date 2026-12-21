use super::*;
struct RowD {
    g: usize,
    id: usize,
    p: f64,
    y: f64,
    mass: f64,
}
fn cheapest(v: &[RowD], p: &[f64], allowed: impl Fn(usize) -> bool, floor: f64) -> Option<usize> {
    (0..v.len())
        .filter(|&i| allowed(i) && p[i] >= floor)
        .min_by(|&i, &j| (v[i].mass / p[i]).total_cmp(&(v[j].mass / p[j])))
}
pub fn run() -> Result<()> {
    let mut menus = Map::<usize, Vec<_>>::new();
    for r in rows(&format!("{RAW}/final/menus.csv"))? {
        let hot = r[8].parse::<f64>()?;
        let m = r[4].parse::<f64>()?;
        let direct = r[7].parse::<f64>()?
            + (hot.log10() - r[7].parse::<f64>()?) * (r[3].parse::<f64>()? - m)
                / (r[5].parse::<f64>()? - m);
        let rec = |x: f64| {
            if x >= hot {
                0.
            } else {
                1. - x / (1. - x) * (1. - hot) / hot
            }
        };
        let p = r[13].parse::<f64>()?;
        let y = r[12].parse::<f64>()?;
        ensure!(
            (p - rec(10f64.powf(direct))).abs() < 1e-10
                && (y - rec(10f64.powf(r[6].parse()?))).abs() < 1e-10
        );
        menus.entry(r[0].parse()?).or_default().push(RowD {
            g: r[1].parse()?,
            id: r[2].parse()?,
            p,
            y,
            mass: r[9].parse()?,
        });
    }
    let mut control = Map::new();
    for r in rows(&format!("{RAW}/final/paths.csv"))? {
        if &r[2] == "high" {
            control.insert(
                (r[0].parse::<usize>()?, r[3].to_string()),
                [r[5].parse::<f64>()?, r[7].parse::<f64>()?],
            );
        }
    }
    let mut log = csv::Writer::from_path(format!("{TRACE}/decisions.csv"))?;
    log.write_record([
        "arm", "menu", "group", "checks", "revealed", "feasible", "pick", "failed", "valid", "hit",
        "regret", "top3",
    ])?;
    let mut out = Map::new();
    for budget in ["0", "1", "2", "20pct"] {
        for policy in [
            "direct",
            "margin",
            "high",
            "confirm",
            "corrected",
            "high_confirm",
        ] {
            if (budget == "0") != matches!(policy, "margin" | "direct") {
                continue;
            }
            let mut counts = Map::<_, [f64; 4]>::new();
            let mut hits = vec![];
            let mut regrets = vec![];
            let mut top = vec![];
            let mut paired_hit = vec![];
            let mut paired_regret = vec![];
            let mut checks = 0;
            let name = format!("{policy}_{budget}");
            for (&id, v) in &menus {
                let g = v[0].g;
                let n = v.len();
                let k = budget.parse::<usize>().unwrap_or(n.div_ceil(5));
                let mut p = v.iter().map(|x| x.p).collect::<Vec<_>>();
                let mut seen = vec![false; n];
                let mut revealed = vec![];
                for _ in 0..k {
                    let found = cheapest(v, &p, |i| seen[i], 0.75);
                    let candidate = if matches!(policy, "confirm" | "corrected") && found.is_none()
                    {
                        cheapest(v, &p, |i| !seen[i], 0.75)
                    } else {
                        None
                    };
                    let j = candidate.unwrap_or_else(|| {
                        (0..n)
                            .filter(|&i| !seen[i])
                            .max_by(|&i, &j| p[i].total_cmp(&p[j]))
                            .unwrap()
                    });
                    seen[j] = true;
                    revealed.push(v[j].id.to_string());
                    checks += 1;
                    p[j] = v[j].y;
                }
                let choice = cheapest(
                    v,
                    &p,
                    |i| !matches!(policy, "confirm" | "high_confirm") || seen[i],
                    if policy == "margin" { 0.8 } else { 0.75 },
                );
                let best = v.iter().map(|x| x.y).fold(0., f64::max);
                let feasible = best >= 0.75;
                let valid = choice.is_some_and(|i| v[i].y >= 0.75);
                let failed = choice.is_some() && !valid;
                let c = counts.entry(g).or_default();
                c[0] += f64::from(failed);
                c[1] += f64::from(choice.is_some());
                c[2] += f64::from(valid);
                c[3] += f64::from(feasible);
                let mut order = (0..n).collect::<Vec<_>>();
                order.sort_by(|&i, &j| p[j].total_cmp(&p[i]));
                let regret = best - v[order[0]].y;
                let hit = f64::from(regret == 0.);
                let top3 = f64::from(order[..3].iter().any(|&i| v[i].y == best));
                hits.push(hit);
                regrets.push(regret);
                top.push(top3);
                let [h, r] = control[&(id, budget.to_string())];
                if policy == "high" {
                    ensure!(hit == h && (regret - r).abs() < 1e-12)
                }
                paired_hit.push((g, hit - h));
                paired_regret.push((g, regret - r));
                log.serialize((
                    &name,
                    id,
                    g,
                    k,
                    revealed.join("|"),
                    feasible,
                    choice.map(|j| v[j].id),
                    failed,
                    valid,
                    hit,
                    regret,
                    top3,
                ))?;
            }
            let sum = |i: usize| counts.values().map(|x| x[i]).sum::<f64>();
            let rate = |i: usize| {
                bootstrap(
                    &counts
                        .values()
                        .map(|x| (x[i], x[i + 1]))
                        .collect::<Vec<_>>(),
                )
            };
            out.insert(name,json!({"checks":checks,"anchors":2*menus.values().map(Vec::len).sum::<usize>(),"menus":menus.len(),"failed":sum(0),"selected":sum(1),"valid":sum(2),"feasible":sum(3),"lost":sum(3)-sum(2),"risk":rate(0),"retention":rate(2),"hit":mean(&hits),"regret":mean(&regrets),"top3":mean(&top),"hit_vs_high":paired(&paired_hit),"regret_vs_high":paired(&paired_regret)}));
        }
    }
    log.flush()?;
    save("decision", out)
}
