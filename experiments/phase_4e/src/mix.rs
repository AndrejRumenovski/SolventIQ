use super::*;
use solventiq_mixtures::{normalize, Basis, Component, Query};
type Key = (usize, usize, usize, usize, u64, Basis, String, String);
#[derive(Clone)]
struct Sweep {
    key: Key,
    ends: [bool; 2],
    inside: Vec<(usize, f64, f64)>,
}
#[derive(Clone)]
struct Obs {
    n: usize,
    sweep: usize,
    mass: bool,
    g: usize,
    f: u8,
    z: f64,
    y: f64,
    a: f64,
    b: f64,
    l: f64,
    u: Vec<f64>,
    extra: Vec<f64>,
}
fn shape(z: f64) -> f64 {
    4. * z * (1. - z)
}
fn load_mix(db: &Data) -> Result<Vec<Obs>> {
    let allowed = mask("mixture")?;
    let mut sweeps = Map::<Key, Sweep>::new();
    let mut ends = Map::new();
    for (i, r) in rows(MIX)?.iter().enumerate() {
        let s = db.ids[&r[0]];
        let f = db.parts[s].1;
        if f != 1 && f != db.test && !db.train(f) {
            continue;
        }
        let doc = db.docs[&norm(&r[17])];
        let t = r[1].parse::<f64>()?.to_bits();
        let y = r[2].parse::<f64>()?.log10();
        ensure!(y.is_finite() && y < 0.);
        let (mut a, mut b) = (db.ids[&r[8]], db.ids[&r[9]]);
        let (mut u, mut v) = (r[6].to_string(), r[7].to_string());
        let (mut z, mut h) = normalize(r[10].parse()?, r[11].parse()?)?;
        if a > b {
            std::mem::swap(&mut a, &mut b);
            std::mem::swap(&mut u, &mut v);
            std::mem::swap(&mut z, &mut h);
        }
        let key = (s, doc, a, b, t, Basis::parse(&r[12])?, u, v);
        let q = sweeps.entry(key.clone()).or_insert_with(|| Sweep {
            key,
            ends: [false; 2],
            inside: vec![],
        });
        if z == 1. || h == 1. {
            q.ends[usize::from(h == 1.)] = true;
            let k = (s, doc, t, if z == 1. { a } else { b });
            let x = ends.entry(k).or_insert(Some(y));
            if *x != Some(y) {
                *x = None;
            }
        } else if allowed.contains(&(i + 1)) {
            q.inside.push((i + 1, z, y));
        }
    }
    let mut obs = vec![];
    for (id, q) in sweeps.into_values().enumerate() {
        if q.ends != [true, true] || q.inside.is_empty() {
            continue;
        }
        let (s, d, i, j, t, basis, _, _) = q.key;
        let (Some(a), Some(b)) = (ends[&(s, d, t, i)], ends[&(s, d, t, j)]) else {
            continue;
        };
        let (g, f) = db.parts[s];
        let t = f64::from_bits(t);
        let mut zs = Set::new();
        if !q
            .inside
            .iter()
            .all(|r| zs.insert((r.1 * 1e10).round() as i64))
        {
            continue;
        }
        let (Some(u), Some(v), Some(r)) = (&db.mol[i].fp, &db.mol[j].fp, &db.mol[s].fp) else {
            continue;
        };
        for (n, z, y) in q.inside {
            let left = Component {
                id: &db.mol[i].raw,
                fraction: z,
                x: 10f64.powf(a),
            };
            let right = Component {
                id: &db.mol[j].raw,
                fraction: 1. - z,
                x: 10f64.powf(b),
            };
            let item = Query::new(basis, t, left, right)?;
            let x = item.features(true).as_slice().to_vec();
            ensure!(Query::new(basis, t, right, left)?.features(true) == item.features(true));
            let mut extra = vec![
                z,
                1. - z,
                t,
                a,
                b,
                (a - b).abs(),
                a.max(b),
                u.tanimoto(v),
                r.tanimoto(u),
                r.tanimoto(v),
            ];
            let mut rk = x.clone();
            for k in 0..8 {
                let (p, h, l) = (u.descriptors[k], v.descriptors[k], r.descriptors[k]);
                extra.extend([
                    p,
                    h,
                    l,
                    (p - h).abs(),
                    (l - p).abs(),
                    (l - h).abs(),
                    z * p + (1. - z) * h,
                ]);
                let scale = [100., 10., 2., 2., 50., 2., 3., 1.][k];
                let dq = (p - h) / scale;
                let w = shape(z) * 298.15 / t;
                rk.extend([
                    w * dq.abs(),
                    w * dq * (2. * z - 1.),
                    w * dq * dq,
                    w * dq * dq * (2. * z - 1.).powi(2),
                    w * l / scale * dq.abs(),
                ]);
            }
            obs.push(Obs {
                n,
                sweep: id,
                mass: basis == Basis::Mass,
                g,
                f,
                z,
                y,
                a,
                b,
                l: item.log_blend(),
                u: rk,
                extra,
            });
        }
    }
    Ok(obs)
}
// Membership above is the archived SIQ2 sweep constructor, retaining its ordinal orientation.
pub fn run() -> Result<()> {
    let db = load("final")?;
    let a = load_mix(&db)?;
    let ex = a
        .iter()
        .map(|r| {
            let mut x = r.u.clone();
            x.push(f64::from(r.mass));
            x.extend_from_slice(&r.extra[2..]);
            // Orientation is fixed by the identity index before computing any features.
            net::Ex {
                id: r.n,
                g: r.g,
                panel: (r.sweep, 0),
                fold: r.f,
                x,
                y: r.y,
                base: r.l,
                gain: shape(r.z),
            }
        })
        .collect::<Vec<_>>();
    let (v, p, _) = net::ensemble(&ex, "binary", false)?;
    let base = v.iter().map(|e| e.id).zip(p).collect::<Map<_, _>>();
    let mut sweeps = Map::<_, Vec<_>>::new();
    for r in a.iter().filter(|r| r.f < 2) {
        sweeps.entry((r.mass, r.sweep)).or_default().push(r);
    }
    let mut old = Map::new();
    for r in rows(&format!("{RAW}/final/mixtures.csv"))? {
        if matches!(&r[0], "mole_phase1" | "mass_rk") {
            old.insert((0, r[1].parse::<usize>()?), r[9].parse::<f64>()?);
        }
    }
    for r in rows("data/processed/phase_4bcd/profiles.csv")? {
        if &r[4] == "spline" && &r[3] != "0" {
            old.insert(
                (r[3].parse::<usize>()?, r[5].parse::<usize>()?),
                r[10].parse::<f64>()?,
            );
        }
    }
    let mut trace = csv::Writer::from_path(format!("{TRACE}/binary.csv"))?;
    trace.write_record("basis,k,sweep,group,fold,id,z,y,raw,truth,flag".split(','))?;
    let mut w = csv::Writer::from_path(format!("{OUT}/binary.csv"))?;
    w.write_record("basis,k,sweeps,groups,n,mae,rmse,raw_invalid,TP,FP,P,N,recall,precision,FPR,peak_location,peak_height,hit,pairwise,coverage,width,delta,lo,hi".split(','))?;
    for mass in [true, false] {
        let label = if mass { "mass" } else { "mole" };
        for k in 0..=3 {
            let mut scores = Map::<_, f64>::new();
            let mut cal = Map::<_, f64>::new();
            let mut delta = vec![];
            let (mut mae, mut sq, mut peak, mut height, mut pair, mut count) =
                (0., 0., 0., 0., 0., 0.);
            let (mut hit, mut m, mut inv, mut pos, mut tp, mut fp) = (0, 0, 0, 0, 0, 0);
            for (&(b, id), a) in &sweeps {
                if b != mass || a.len() <= k {
                    continue;
                }
                let mut chosen = Set::new();
                let mut knots = vec![(0., 0.), (1., 0.)];
                for j in 1..=k {
                    let target = j as f64 / (k + 1) as f64;
                    let r = a
                        .iter()
                        .filter(|u| !chosen.contains(&u.n))
                        .min_by(|u, v| (u.z - target).abs().total_cmp(&(v.z - target).abs()))
                        .unwrap();
                    chosen.insert(r.n);
                    knots.push((r.z, r.y - base[&r.n]));
                }
                knots.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut grid = vec![(0., a[0].b, a[0].b), (1., a[0].a, a[0].a)];
                let mut hidden = vec![];
                for r in a {
                    if chosen.contains(&r.n) {
                        grid.push((r.z, r.y, r.y));
                        continue;
                    }
                    let j = knots.partition_point(|p| p.0 < r.z);
                    let (l, u) = knots[j - 1];
                    let (h, v) = knots[j];
                    let z = base[&r.n] + u + (v - u) * (r.z - l) / (h - l);
                    ensure!(z.is_finite());
                    let pred = z.min(-1e-10);
                    let e = (pred - r.y).abs();
                    let yes = r.y > r.a.max(r.b) + 0.1;
                    let flag = pred > r.a.max(r.b) + 0.1;
                    trace.serialize((label, k, id, r.g, r.f, r.n, r.z, r.y, z, yes, flag))?;
                    let map = if r.f == 1 { &mut cal } else { &mut scores };
                    let t = map.entry(r.g).or_default();
                    *t = t.max(e);
                    if r.f == 1 {
                        continue;
                    }
                    delta.push((r.g, e - (old[&(k, r.n)].min(-1e-10) - r.y).abs(), 1.));
                    mae += e;
                    sq += e * e;
                    inv += usize::from(z >= 0.);
                    pos += usize::from(yes);
                    tp += usize::from(yes && flag);
                    fp += usize::from(!yes && flag);
                    grid.push((r.z, r.y, pred));
                    hidden.push((r.y, pred));
                }
                if a[0].f == 1 {
                    continue;
                }
                for (i, &(y, p)) in hidden.iter().enumerate() {
                    for &(u, v) in &hidden[..i] {
                        if y != u {
                            count += 1.;
                            pair += if p == v {
                                0.5
                            } else {
                                f64::from((p - v) * (y - u) > 0.)
                            };
                        }
                    }
                }
                let best = grid.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
                let pick = grid.iter().max_by(|a, b| a.2.total_cmp(&b.2)).unwrap();
                hit += usize::from(pick.1 == best.1);
                peak += (pick.0 - best.0).abs();
                height += (pick.2 - best.1).abs();
                m += 1;
            }
            ensure!(scores.keys().all(|g| !cal.contains_key(g)));
            let q = eval::q90(&cal)?;
            let n = delta.len();
            let f = m as f64;
            w.serialize((
                label,
                k,
                m,
                scores.len(),
                n,
                mae / n as f64,
                (sq / n as f64).sqrt(),
                inv,
                [tp, fp, pos, n - pos],
                [
                    tp as f64 / pos as f64,
                    tp as f64 / (tp + fp) as f64,
                    fp as f64 / (n - pos) as f64,
                    peak / f,
                    height / f,
                    hit as f64 / f,
                    pair / count,
                    scores.values().filter(|&&e| e <= q).count() as f64 / scores.len() as f64,
                    2. * q,
                ],
                eval::ci(&delta),
            ))?;
        }
    }
    Ok(())
}
