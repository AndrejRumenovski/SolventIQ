//! EF5 post hoc screening diagnostic. Every returned set is nonempty.
use anyhow::{ensure, Result};
use std::collections::BTreeMap as Map;
const DIR: &str = "data/processed/phase_4e";
const OUT: &str = "benchmarks/phase_4e";
#[derive(Default)]
struct Panel {
    pred: Vec<f64>,
    truth: Vec<f64>,
}
fn first_max(x: &[f64]) -> usize {
    (1..x.len()).fold(0, |a, b| if x[b] > x[a] { b } else { a })
}
impl Panel {
    fn gaps(&self) -> (Vec<f64>, f64) {
        let top = self.pred[first_max(&self.pred)];
        (
            self.pred.iter().map(|z| top - z).collect(),
            top - self.pred[first_max(&self.truth)],
        )
    }
}
fn main() -> Result<()> {
    let mut arms = Map::<_, Map<_, Panel>>::new();
    for row in csv::Reader::from_path(format!("{DIR}/shots.csv"))?.records() {
        let r = row?;
        if !matches!(&r[3], "plain_gp" | "contrast_gp" | "rank_gp" | "blend_gp") {
            continue;
        }
        let p = arms
            .entry((
                r[0].parse::<usize>()?,
                r[1].parse::<usize>()?,
                r[3].to_owned(),
            ))
            .or_default()
            .entry((
                r[6].parse::<bool>()?,
                r[5].parse::<usize>()?,
                r[2].parse::<usize>()?,
            ))
            .or_default();
        p.truth.push(r[7].parse()?);
        p.pred.push(r[8].parse()?);
    }
    let mut w = csv::Writer::from_path(format!("{OUT}/sets.csv"))?;
    w.write_record("q,k,model,cal_groups,groups,panels,threshold,mean_size,removed_frac,excluded_leaders,group_coverage,singletons,single_hits,singleton_accuracy,utility".split(','))?;
    for ((q, k, model), panels) in arms {
        let mut cal = Map::<usize, f64>::new();
        for (&(c, g, _), p) in &panels {
            ensure!(p.pred.len() == q && p.truth.iter().chain(&p.pred).all(|x| x.is_finite()));
            if c {
                let a = cal.entry(g).or_default();
                *a = a.max(p.gaps().1);
            }
        }
        let mut scores = cal.values().copied().collect::<Vec<_>>();
        scores.sort_by(f64::total_cmp);
        let rank = (9 * (cal.len() + 1)).div_ceil(10);
        ensure!(rank <= scores.len());
        let cutoff = scores[rank - 1];
        let (mut n, mut kept, mut miss, mut single, mut hits) = (0usize, 0, 0, 0, 0);
        let mut groups = Map::new();
        for ((c, g, _), p) in panels {
            if c {
                continue;
            }
            ensure!(!cal.contains_key(&g));
            let (v, gap) = p.gaps();
            let size = v.iter().filter(|&&x| x <= cutoff).count();
            ensure!(size >= 1);
            *groups.entry(g).or_insert(true) &= gap <= cutoff;
            n += 1;
            kept += size;
            miss += usize::from(gap > cutoff);
            single += usize::from(size == 1);
            hits += usize::from(size == 1 && gap <= cutoff);
        }
        let frac = 1. - kept as f64 / (n * q) as f64;
        let cov = groups.values().filter(|&&b| b).count() as f64 / groups.len() as f64;
        w.serialize((
            q,
            k,
            model,
            cal.len(),
            groups.len(),
            n,
            cutoff,
            kept as f64 / n as f64,
            frac,
            miss,
            cov,
            single,
            hits,
            (single > 0).then(|| hits as f64 / single as f64),
            frac >= 0.5 && cov >= 0.9,
        ))?;
    }
    w.flush()?;
    confusion()
}
fn confusion() -> Result<()> {
    let mut arms = Map::<_, Map<_, [usize; 3]>>::new();
    for row in csv::Reader::from_path(format!("{DIR}/binary.csv"))?.records() {
        let r = row?;
        if &r[1] != "0" || &r[4] != "0" {
            continue;
        }
        let v = arms
            .entry(r[0].to_string())
            .or_default()
            .entry(r[3].to_string())
            .or_default();
        let y = r[9].parse::<bool>()?;
        let p = r[10].parse::<bool>()?;
        v[0] += usize::from(y && p);
        v[1] += usize::from(y);
        v[2] += usize::from(p);
    }
    let mut w = csv::Writer::from_path(format!("{OUT}/alerts.csv"))?;
    w.write_record("basis,metric,groups,point,lo,hi,defined".split(','))?;
    for (b, g) in arms {
        let a = g.values().collect::<Vec<_>>();
        for (i, metric) in [(1, "recall"), (2, "precision")] {
            let mut ratios = vec![];
            let mut state = 4219u64;
            for _ in 0..10000 {
                let (mut x, mut n) = (0, 0);
                for _ in &a {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    let r = a[state as usize % a.len()];
                    x += r[0];
                    n += r[i];
                }
                if n > 0 {
                    ratios.push(x as f64 / n as f64)
                }
            }
            ratios.sort_by(f64::total_cmp);
            let sum = |j: usize| a.iter().map(|v| v[j]).sum::<usize>() as f64;
            let l = ratios.len();
            w.serialize((
                &b,
                metric,
                g.len(),
                sum(0) / sum(i),
                ratios[l / 40],
                ratios[l - 1 - l / 40],
                l,
            ))?;
        }
    }
    Ok(w.flush()?)
}
#[test]
fn keep_first_tied_leader() {
    let a = Panel {
        pred: vec![-3., -1., -1.],
        truth: vec![-1., -1., -2.],
    };
    assert_eq!(a.gaps(), (vec![2., 0., 0.], 2.));
}
