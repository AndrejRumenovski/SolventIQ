use super::*;
use rayon::prelude::*;
use solventiq_ml::{inputs, Input, D};
use solventiq_review::condition::{Member, Panel};
fn key(k: &str) -> u64 {
    u64::from_be_bytes(Sha256::digest(k.as_bytes())[..8].try_into().unwrap())
}
fn dot(a: &Input, b: &Input) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
struct Ranker {
    mu: Input,
    sd: Input,
    w: [Input; 2],
}
impl Ranker {
    fn score(&self, x: Input) -> [f64; 2] {
        self.w.map(|w| dot(&w, &self.normalize(x)))
    }
    fn normalize(&self, x: Input) -> Input {
        std::array::from_fn(|i| (x[i] - self.mu[i]) / self.sd[i])
    }
    fn fit(mut x: Vec<Vec<(Input, f64)>>) -> Self {
        let n = x.iter().map(Vec::len).sum::<usize>() as f64;
        let mu = std::array::from_fn(|i| x.iter().flatten().map(|r| r.0[i]).sum::<f64>() / n);
        let sd = std::array::from_fn(|i| {
            (x.iter()
                .flatten()
                .map(|r| (r.0[i] - mu[i]).powi(2))
                .sum::<f64>()
                / n)
                .sqrt()
                .max(1e-9)
        });
        let mut m = Self {
            mu,
            sd,
            w: [[0.; D]; 2],
        };
        for (v, _) in x.iter_mut().flatten() {
            *v = m.normalize(*v);
        }
        for _ in 0..80 {
            // Collect before summing to preserve the same order across thread counts.
            let gradients = x
                .par_iter()
                .map(|p| {
                    let mut grad = [[0.; D]; 2];
                    let top = p.iter().map(|r| r.1).fold(f64::NEG_INFINITY, f64::max);
                    let count = p.iter().filter(|r| r.1 == top).count() as f64;
                    let s = p.iter().map(|r| dot(&m.w[1], &r.0)).collect::<Vec<_>>();
                    let max = s.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                    let z = s.iter().map(|r| (r - max).exp()).sum::<f64>();
                    for (i, (v, y)) in p.iter().enumerate() {
                        let l = (s[i] - max).exp() / z - f64::from(*y == top) / count;
                        for (a, b) in grad[1].iter_mut().zip(v) {
                            *a += l * b;
                        }
                        for (u, t) in &p[..i] {
                            if y == t {
                                continue;
                            }
                            let dx: Input = std::array::from_fn(|j| v[j] - u[j]);
                            let sign = (y - t).signum();
                            let a = -sign / (1. + (sign * dot(&m.w[0], &dx)).exp()) * 2.
                                / (p.len() * (p.len() - 1)) as f64;
                            for (g, d) in grad[0].iter_mut().zip(dx) {
                                *g += a * d
                            }
                        }
                    }
                    grad
                })
                .collect::<Vec<_>>();
            for (h, w) in m.w.iter_mut().enumerate() {
                for (j, v) in w.iter_mut().enumerate() {
                    *v -= 0.05
                        * (0.01 * *v
                            + gradients.iter().map(|g| g[h][j]).sum::<f64>() / x.len() as f64);
                }
            }
        }
        m
    }
}
struct Score {
    n: usize,
    g: usize,
    cal: bool,
    metric: [f64; 8],
    loss: Vec<Error>,
    novel: bool,
    scaffold: String,
}
fn rank(x: &[f64]) -> Vec<f64> {
    x.iter()
        .map(|v| {
            x.iter()
                .map(|a| {
                    if a > v {
                        1.
                    } else if a == v {
                        0.5
                    } else {
                        0.
                    }
                })
                .sum::<f64>()
                - 0.5
        })
        .collect()
}
fn metrics(y: &[f64], p: &[f64]) -> [f64; 8] {
    let top = y.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let mut idx = (0..y.len()).collect::<Vec<_>>();
    idx.sort_by(|&i, &j| p[j].total_cmp(&p[i]).then(j.cmp(&i)));
    let pos = idx.iter().position(|&i| y[i] == top).unwrap();
    let loss = top - y[idx[0]];
    let (a, b) = (rank(y), rank(p));
    let c = (y.len() - 1) as f64 / 2.;
    let mut pairs = 0.;
    let mut correct = 0.;
    for i in 0..y.len() {
        for j in 0..i {
            if y[i] != y[j] {
                pairs += 1.;
                correct += if p[i] == p[j] {
                    0.5
                } else {
                    f64::from((p[i] - p[j]) * (y[i] - y[j]) > 0.)
                }
            }
        }
    }
    let ss = |s: &Vec<f64>| s.iter().map(|v| (v - c).powi(2)).sum::<f64>();
    let corr = a
        .iter()
        .zip(&b)
        .map(|(x, z)| (x - c) * (z - c))
        .sum::<f64>()
        / (ss(&a) * ss(&b)).sqrt();
    [
        f64::from(pos == 0),
        f64::from(pos < 3),
        f64::from(pos < 5),
        loss,
        correct / pairs,
        corr,
        f64::from(loss <= 0.05),
        y.iter().zip(p).map(|(y, p)| (y - p).abs()).sum::<f64>() / y.len() as f64,
    ]
}
fn summarize(rows: &[&Score], base: &[&Score], reg: bool) -> V {
    let test = rows.iter().filter(|p| !p.cal).copied().collect::<Vec<_>>();
    let agg = |k: usize| {
        mean(
            &test
                .iter()
                .map(|p| p.metric[k])
                .filter(|x| x.is_finite())
                .collect::<Vec<_>>(),
        )
    };
    let diff = |k: usize| {
        paired(
            &rows
                .iter()
                .zip(base)
                .filter(|(x, _)| !x.cal)
                .map(|(x, b)| (x.g, x.metric[k] - b.metric[k]))
                .collect::<Vec<_>>(),
        )
    };
    let mut obj = json!({"panels":test.len(),"groups":test.iter().map(|p|p.g).collect::<Set<_>>().len(),"hit":agg(0),"top3":agg(1),"top5":agg(2),"regret":agg(3),"pairs":agg(4),"spearman":agg(5),"near":agg(6),"hit_diff":diff(0),"regret_diff":diff(3)});
    if reg {
        let mut v = rows
            .iter()
            .flat_map(|p| p.loss.iter().copied())
            .collect::<Vec<_>>();
        obj["mae"] = json!(agg(7));
        obj["error_diff"] = diff(7);
        obj["scaled"] = bands(&v);
        for p in &mut v {
            p.scale = 1.;
        }
        obj["constant"] = bands(&v);
        let mut shift = Map::new();
        for novel in [false, true] {
            let a = test
                .iter()
                .filter(|x| x.novel == novel)
                .copied()
                .collect::<Vec<_>>();
            let q = obj["scaled"]["q"].as_f64().unwrap_or(f64::NAN);
            let g = a.iter().map(|p| p.g).collect::<Set<_>>();
            let fail = a
                .iter()
                .filter(|p| p.loss.iter().any(|r| r.e > q * r.scale))
                .map(|p| p.g)
                .collect::<Set<_>>();
            shift.insert(novel.to_string(),json!({"groups":g.len(),"distinct_scaffolds":a.iter().map(|p|&p.scaffold).collect::<Set<_>>().len(),"mae":mean(&a.iter().map(|p|p.metric[7]).collect::<Vec<_>>()),"complete":if q.is_finite(){Some(1.-fail.len() as f64/g.len() as f64)}else{None}}));
        }
        obj["unseen_scaffold"] = json!(shift);
    }
    obj
}
pub fn run(d: &Data) -> Result<()> {
    let mut panels = Map::<_, Vec<_>>::new();
    let mut bases = Map::new();
    for r in csv::Reader::from_path(format!("{RAW}/final/blind.csv"))?.records() {
        let r = r?;
        if &r[0] == "blend" {
            bases.insert(r[1].parse::<usize>()?, r[5].parse::<f64>()?);
        }
    }
    let mut known = Set::new();
    for r in &d.pure {
        if r.fold >= 2 {
            known.insert(&d.mol[r.s].scaffold);
        }
        if !r.unsafe_t && !r.transition {
            panels.entry((r.panel, r.t.to_bits())).or_default().push(r);
        }
    }
    panels.retain(|_, p| {
        p.len() >= 4 && p.iter().map(|r| &d.mol[r.b].key).collect::<Set<_>>().len() == p.len()
    });
    let features = |r: &Row| inputs(d.feat(r.s), d.feat(r.b), r.t).unwrap();
    let x = panels
        .values()
        .filter(|p| p[0].fold >= 2)
        .map(|p| p.iter().map(|r| (features(r), r.y)).collect())
        .collect::<Vec<_>>();
    let clock = Instant::now();
    let ranker = Ranker::fit(x);
    eprintln!("ranking_fit {}", clock.elapsed().as_secs_f64());
    let t = Instant::now();
    let mut scores = Map::<_, Vec<_>>::new();
    let mut log = csv::Writer::from_path(format!("{TRACE}/panels.csv"))?;
    log.write_record([
        "queries",
        "panel",
        "k",
        "method",
        "group",
        "cal",
        "id",
        "references",
        "y",
        "raw",
        "score",
        "sd",
        "unseen_scaffold",
    ])?;
    for p in panels.values_mut().filter(|p| p[0].fold < 2) {
        p.sort_by_key(|r| {
            key(&format!(
                "shot7391/{}/{}/{}/{}",
                r.doc, r.panel, r.t, d.mol[r.b].raw
            ))
        });
        let members = p
            .iter()
            .map(|r| Member {
                solvent_id: &d.mol[r.b].key,
                solvent: d.feat(r.b),
                baseline_log10: bases[&r.n],
            })
            .collect::<Vec<_>>();
        for (q, random) in [(3, false), (3, true), (6, false)] {
            if p.len() <= q {
                continue;
            }
            let mut panel = Panel::new(&members, q)?;
            let mut refs = vec![];
            let first = p[0];
            let scaffold = &d.mol[first.s].scaffold;
            let novel = !known.contains(scaffold);
            let y = p[..q].iter().map(|r| r.y).collect::<Vec<_>>();
            let ranks = p[..q]
                .iter()
                .map(|r| ranker.score(features(r)))
                .collect::<Vec<_>>();
            for k in 0..=(p.len() - q).min(if q == 6 || random { 1 } else { 10 }) {
                if [0, 1, 2, 3, 5, 10].contains(&k) {
                    let a = (0..q)
                        .map(|i| panel.estimate(i))
                        .collect::<Result<Vec<_>>>()?;
                    let prefix = refs.join("|");
                    for name in [
                        "offset",
                        "gp",
                        "weighted",
                        "nearest",
                        "affine",
                        "pair",
                        "list",
                        "random_gp",
                    ] {
                        let reg = !matches!(name, "pair" | "list");
                        if random != (name == "random_gp") || (!reg && (q != 6 || k != 0)) {
                            continue;
                        }
                        let mut pred = vec![];
                        let mut loss = vec![];
                        for (i, u) in a.iter().enumerate() {
                            let z = match name {
                                "offset" => u.offset,
                                "weighted" => u.weighted,
                                "nearest" => u.nearest,
                                "affine" => u.affine,
                                "pair" => ranks[i][0],
                                "list" => ranks[i][1],
                                _ => u.gp,
                            };
                            let value = if reg { z.min(-1e-10) } else { z };
                            log.serialize((
                                q,
                                first.n,
                                k,
                                name,
                                first.group,
                                first.fold == 1,
                                p[i].n,
                                &prefix,
                                y[i],
                                z,
                                value,
                                u.sd,
                                novel,
                            ))?;
                            pred.push(value);
                            loss.push(Error {
                                g: first.group,
                                cal: first.fold == 1,
                                e: (value - y[i]).abs(),
                                scale: u.sd,
                            });
                        }
                        scores.entry((q, k, name)).or_default().push(Score {
                            n: p.len(),
                            g: first.group,
                            cal: first.fold == 1,
                            metric: metrics(&y, &pred),
                            loss,
                            novel,
                            scaffold: scaffold.clone(),
                        });
                    }
                }
                if let Some(i) = if random {
                    (k == 0).then_some(q)
                } else {
                    panel.next_reference()
                } {
                    refs.push(p[i].n.to_string());
                    panel.observe(i, p[i].y)?;
                }
            }
        }
    }
    log.flush()?;
    eprintln!("conditioning_rank_trace {}", t.elapsed().as_secs_f64());
    let t = Instant::now();
    let mut out = Map::new();
    for (&(q, k, name), v) in &scores {
        for (label, limit) in [("available", 4), ("fixed", 13)] {
            if q == 6 && limit == 13 {
                continue;
            }
            let valid = |x: &&Score| x.n >= limit;
            let a = v.iter().filter(valid).collect::<Vec<_>>();
            let b = scores[&(q, k, "offset")]
                .iter()
                .filter(valid)
                .collect::<Vec<_>>();
            out.insert(
                format!("{label}_{q}_{k}_{name}"),
                summarize(&a, &b, !matches!(name, "pair" | "list")),
            );
        }
    }
    eprintln!("intervals_and_bootstrap {}", t.elapsed().as_secs_f64());
    save("panels", out)
}
#[test]
fn tie() {
    let m = metrics(&[1., 2., 2.], &[1., 2., 2.]);
    assert_eq!(m[0], 1.);
    assert_eq!(m[5], 1.);
}
