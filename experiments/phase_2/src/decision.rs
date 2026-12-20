use super::*;
use solventiq_crystallization::cooling;
#[derive(Clone, Copy)]
struct Entry {
    r: Row,
    hot: f64,
    mid: f64,
    mt: f64,
    ht: f64,
    p: f64,
    inv: f64,
    scale: f64,
    mass: f64,
}
impl Entry {
    fn recovery(&self, p: f64, load: f64) -> f64 {
        if !p.is_finite() || p >= 0. {
            return 0.;
        }
        cooling(self.hot, 10f64.powf(p), 1., load).map_or(0., |b| b.recovery)
    }
    fn truth(&self) -> f64 {
        self.recovery(self.r.y, 1.)
    }
    fn cost(&self, rec: f64) -> f64 {
        self.mass / rec
    }
}
fn build(db: &Data) -> Vec<Vec<Entry>> {
    let mut sets = Map::<_, Map<_, Vec<_>>>::new();
    for s in temperature::series(db) {
        let r = s.v[0];
        let m = s.v[s.mid];
        let h = *s.v.last().unwrap();
        if s.v.iter().any(|j| j.transition || j.ambiguous)
            || db.mol[r.b].uncertain
            || db.mol[r.s].fp.is_none()
            || db.mol[r.b].fp.is_none()
        {
            continue;
        }
        let hot = 10f64.powf(h.y);
        let mass = (1. - hot) / hot * db.feat(r.b).descriptors[0] / db.feat(r.s).descriptors[0];
        if !(mass > 0. && mass.is_finite()) {
            continue;
        }
        let f = |inv| temperature::line(r.t, (m.t, m.y), (h.t, h.y), inv);
        sets.entry((r.panel, r.t.to_bits(), h.t.to_bits()))
            .or_default()
            .entry(&db.mol[r.b].key)
            .or_default()
            .push(Entry {
                r,
                hot,
                mid: m.y,
                mt: m.t,
                ht: h.t,
                p: f(false),
                inv: f(true),
                scale: 1. + (m.t - r.t) / 20.,
                mass,
            });
    }
    sets.into_values()
        .map(|z| {
            z.into_values()
                .filter(|a| a.len() == 1)
                .flatten()
                .collect::<Vec<_>>()
        })
        .filter(|v| v.len() >= 3)
        .collect()
}
fn choose(v: &[Entry], pred: &[f64], floor: f64) -> Option<usize> {
    (0..v.len())
        .filter(|&i| pred[i] >= floor)
        .min_by(|&i, &j| v[i].cost(pred[i]).total_cmp(&v[j].cost(pred[j])))
}
fn screen(menus: &[Vec<Entry>], floor: f64, load: f64, method: &str, radius: f64) -> V {
    let mut feasible = 0;
    let mut valid = 0;
    let mut num = 0;
    let mut regret = vec![];
    let mut kg = vec![];
    let mut ex = 0;
    let mut err = vec![];
    let mut possible = 0;
    let mut invalid = 0;
    let margin = match method {
        "m05" => 0.05,
        "m10" => 0.1,
        _ => 0.,
    };
    for v in menus {
        let truth: Vec<_> = v.iter().map(|e| e.recovery(e.r.y, load)).collect();
        let p: Vec<_> = v
            .iter()
            .map(|e| {
                let y = match method {
                    "inv" => e.inv,
                    "bound" => e.p + radius * e.scale,
                    _ => e.p,
                };
                invalid += usize::from(y >= 0.);
                e.recovery(y, load)
            })
            .collect();
        let best = choose(v, &truth, floor);
        feasible += usize::from(best.is_some());
        for (&a, &b) in truth.iter().zip(&p) {
            err.push((a - b).abs());
            if a >= floor {
                possible += 1;
                ex += usize::from(b < floor + margin);
            }
        }
        if let Some(i) = choose(v, &p, floor + margin) {
            num += 1;
            if truth[i] >= floor {
                valid += 1;
                let j = best.unwrap();
                regret.push((v[i].cost(truth[i]) - v[j].cost(truth[j])) / load);
                kg.push((v[i].cost(truth[i]) - v[i].cost(p[i])).abs() / load);
            }
        }
    }
    json!({"menus":menus.len(),"feasible":feasible,"valid":valid,"selected":num,"violations":num-valid,"abstained":menus.len()-num,"retention":valid as f64/feasible as f64,"risk":(num-valid)as f64/num as f64,"regret_kg_valid":mean(&regret),"error_kg_valid":mean(&kg),"recovery_mae":mean(&err),"invalid_upper_or_prediction":invalid,"feasible_solvents":possible,"excluded":ex})
}
// Only the predicted state, reference inputs and training residuals enter the policy.
#[derive(Clone)]
struct Forecast {
    mass: f64,
    p: f64,
    scenario: Vec<f64>,
}
fn next(m: &[Forecast], sim: &[Vec<f64>], seen: &[bool], policy: &str, order: &[u64]) -> usize {
    let score = |i: usize| {
        let f = &m[i];
        let best = m
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != i)
            .map(|(_, q)| q.p)
            .fold(0., f64::max);
        let mean_s = mean(&f.scenario);
        let variance =
            f.scenario.iter().map(|x| (x - mean_s).powi(2)).sum::<f64>() / f.scenario.len() as f64;
        let div = 1.
            - (0..m.len())
                .filter(|&j| seen[j])
                .map(|j| sim[i][j])
                .fold(0., f64::max);
        match policy {
            "high" => f.p,
            "low" => -f.p,
            "diverse" => div,
            "uncertainty" => variance,
            "information" => {
                variance
                    * (0..m.len())
                        .filter(|&j| !seen[j])
                        .map(|j| sim[i][j].powi(2))
                        .sum::<f64>()
            }
            "ei" => f.scenario.iter().map(|x| (x - best).max(0.)).sum(),
            "loss" => f
                .scenario
                .iter()
                .map(|x| {
                    if f.p >= best {
                        (best - x).max(0.)
                    } else {
                        (x - best).max(0.)
                    }
                })
                .sum(),
            "constraint" => {
                f.scenario
                    .iter()
                    .filter(|&&x| (x >= 0.75) != (f.p >= 0.75))
                    .count() as f64
                    / f.mass.sqrt()
            }
            "uniform" => -(i as f64),
            "random" => order[i] as f64,
            _ => unreachable!(),
        }
    };
    (0..m.len())
        .filter(|&i| !seen[i])
        .max_by(|&i, &j| score(i).total_cmp(&score(j)))
        .unwrap()
}
fn assess(v: &[Entry], m: &[Forecast], k: usize) -> [f64; 8] {
    let truth: Vec<_> = v.iter().map(Entry::truth).collect();
    let pred: Vec<_> = m.iter().map(|e| e.p).collect();
    let mut rank: Vec<_> = (0..v.len()).collect();
    rank.sort_by(|&i, &j| pred[j].total_cmp(&pred[i]));
    let best = truth.iter().copied().fold(0., f64::max);
    let i = rank[0];
    let hit = |i: usize| f64::from(truth[i] == best);
    let opt = choose(v, &pred, 0.75);
    [
        k as f64,
        hit(i),
        rank[..3].iter().map(|&j| hit(j)).fold(0., f64::max),
        best - truth[i],
        (truth[i] - pred[i]).abs(),
        f64::from(opt.is_some_and(|j| truth[j] < 0.75)),
        f64::from(opt.is_some_and(|j| truth[j] >= 0.75)),
        f64::from(opt.is_none() && choose(v, &truth, 0.75).is_some()),
    ]
}

pub fn run(db: &Data) -> Result<()> {
    let all = build(db);
    let mut residual = vec![];
    let mut cal = Map::<_, f64>::new();
    for e in all.iter().flatten() {
        let s = (e.r.y - e.p) / e.scale;
        if db.train(e.r.fold) {
            residual.push(s)
        } else if e.r.fold == 1 {
            let a = cal.entry(e.r.group).or_default();
            *a = a.max(s.abs());
        }
    }
    let radius = q(&cal.values().copied().collect::<Vec<_>>(), 0.9).unwrap();
    residual.sort_by(f64::total_cmp);
    let scenarios: Vec<_> = (0..31)
        .map(|j| residual[residual.len() * (2 * j + 1) / 62])
        .collect();
    let menus: Vec<_> = all.into_iter().filter(|v| v[0].r.fold == db.test).collect();
    let mut results = Map::new();
    for load in [1., 0.8] {
        for floor in [0.5, 0.75, 0.9] {
            for method in ["raw", "inv", "m05", "m10", "bound"] {
                results.insert(
                    format!("{load}_{floor}_{method}"),
                    screen(&menus, floor, load, method, radius),
                );
            }
        }
    }
    let mut w = csv::Writer::from_path(format!("{}/menus.csv", db.raw))?;
    w.write_record([
        "menu", "group", "row", "t", "mt", "ht", "y", "mid", "hot_x", "mass", "direct", "inverse",
        "truth", "pred",
    ])?;
    let mut log = csv::Writer::from_path(format!("{}/paths.csv", db.raw))?;
    log.write_record([
        "menu", "group", "policy", "budget", "checks", "hit", "top3", "regret", "mae", "failed",
        "valid", "missed",
    ])?;
    let mut scores = Map::<_, Vec<_>>::new();
    for (id, v) in menus.iter().enumerate() {
        let g = v[0].r.group;
        for e in v {
            w.serialize((
                id,
                g,
                e.r.n,
                e.r.t,
                e.mt,
                e.ht,
                e.r.y,
                e.mid,
                e.hot,
                e.mass,
                e.p,
                e.inv,
                e.truth(),
                e.recovery(e.p, 1.),
            ))?;
        }
        let n = v.len();
        let sim: Vec<Vec<f64>> = v
            .iter()
            .map(|a| {
                v.iter()
                    .map(|b| db.feat(a.r.b).tanimoto(db.feat(b.r.b)))
                    .collect()
            })
            .collect();
        let inputs: Vec<_> = v
            .iter()
            .map(|e| Forecast {
                mass: e.mass,
                p: e.recovery(e.p, 1.),
                scenario: scenarios
                    .iter()
                    .map(|&s| e.recovery(e.p + s * e.scale, 1.))
                    .collect(),
            })
            .collect();
        let budgets = [
            ("0", 0),
            ("1", 1),
            ("2", 2),
            ("3", 3),
            ("5", 5),
            ("10", 10),
            ("20pct", n.div_ceil(5)),
            ("all", n),
        ];
        for policy in [
            "random",
            "uniform",
            "high",
            "low",
            "diverse",
            "information",
            "ei",
            "uncertainty",
            "loss",
            "constraint",
        ] {
            let reps = if policy == "random" { 32 } else { 1 };
            let mut avg = [[0.; 8]; 8];
            for rep in 0..reps {
                let order: Vec<_> = v
                    .iter()
                    .map(|e| hash(&format!("checks/{rep}/{}", e.r.n)))
                    .collect();
                let mut m = inputs.clone();
                let mut seen = vec![false; n];
                for k in 0..=n {
                    for (j, &(_, b)) in budgets.iter().enumerate() {
                        if b.min(n) == k {
                            for (s, a) in avg[j].iter_mut().zip(assess(v, &m, k)) {
                                *s += a / reps as f64;
                            }
                        }
                    }
                    if k == n {
                        break;
                    }
                    let i = next(&m, &sim, &seen, policy, &order);
                    seen[i] = true;
                    m[i].p = v[i].truth();
                }
            }
            for (j, &(budget, _)) in budgets.iter().enumerate() {
                let a = avg[j];
                log.serialize((id, g, policy, budget, a))?;
                scores.entry((budget, policy)).or_default().push((g, a));
            }
        }
    }
    let mut replay = Map::new();
    for (&(b, p), a) in &scores {
        let stat = |i| mean(&a.iter().map(|row| row.1[i]).collect::<Vec<f64>>());
        let diff = |i, base| {
            let mut by = Map::<_, Vec<f64>>::new();
            for ((g, x), (_, y)) in a.iter().zip(&scores[&(b, base)]) {
                by.entry(*g).or_default().push(x[i] - y[i]);
            }
            paired(&by)
        };
        replay.insert(format!("{b}_{p}"),json!({"checks":stat(0),"hit":stat(1),"top3":stat(2),"regret":stat(3),"mae":stat(4),"failed":stat(5),"valid":stat(6),"missed":stat(7),"hit_vs_low":diff(1,"low"),"regret_vs_low":diff(3,"low"),"regret_vs_random":diff(3,"random")}));
    }
    save(
        &format!("{}/cooling.json", db.out),
        json!({"radius":radius,"cal_components":cal.len(),"training_quantiles":scenarios,"menus":menus.len(),"solvents":menus.iter().map(Vec::len).sum::<usize>(),"screens":results,"policies":replay}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn observed_never_selected_twice() {
        let f = Forecast {
            mass: 1.,
            p: 0.5,
            scenario: vec![0.4, 0.6],
        };
        assert_eq!(
            next(
                &[f.clone(), f],
                &[vec![1., 0.], vec![0., 1.]],
                &[true, false],
                "loss",
                &[0, 0]
            ),
            1
        );
    }
}
