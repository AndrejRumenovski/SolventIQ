//! Fixed architecture full batch CPU training. One bond-weighted message pass then
//! atom MLP, permutation-invariant pooling and a joint solute/solvent head.
use super::*;
use candle_core::{DType, Device, Tensor as T, Var};
use candle_nn::{AdamW, Optimizer, ParamsAdamW};
const D: usize = 16;
const H: usize = 16;
const DEVICE: &Device = &Device::Cpu;
fn atoms(s: &str, messages: bool) -> Result<Vec<Vec<f32>>> {
    let m = solventiq_chemistry::graph(s)?;
    let xx: Vec<_> = m
        .atoms()
        .map(|(i, a)| {
            let mut x = [0f32; D];
            x[match a.element.atomic_number() {
                6 => 0,
                7 => 1,
                8 => 2,
                9 => 3,
                16 => 4,
                17 => 5,
                35 => 6,
                15 => 7,
                _ => 8,
            }] = 1.;
            x[9] = a.aromatic as u8 as f32;
            x[10] = a.charge as f32;
            x[11] = m.degree(i) as f32 / 4.;
            x[12] = a
                .hydrogen_count
                .unwrap_or_else(|| m.implicit_hydrogen_count(i)) as f32
                / 4.;
            x[13] = m
                .neighbors(i)
                .map(|(_, b)| m.bond(b).order.order_value().unwrap_or(0.))
                .sum::<f32>()
                / 5.;
            x[14] = a.isotope.is_some() as u8 as f32;
            x[15] = 1.;
            x
        })
        .collect();
    Ok(m.atoms()
        .map(|(i, _)| {
            let mut a = xx[i.0 as usize].to_vec();
            if messages {
                let mut b = [0.; D];
                for (j, k) in m.neighbors(i) {
                    let w = m.bond(k).order.order_value().unwrap_or(1.) / 4.;
                    for (v, t) in b.iter_mut().zip(xx[j.0 as usize]) {
                        *v += w * t;
                    }
                }
                a.extend(b);
            }
            a
        })
        .collect())
}
fn mat(n: usize, d: usize, seed: u64) -> candle_core::Result<Var> {
    let x = (0..n * d)
        .map(|i| {
            ((hash(&format!("net-{seed}-{i}")) >> 40) as f32 / 8388608. - 1.)
                * (6. / (n + d) as f32).sqrt()
        })
        .collect();
    Var::from_vec(x, (n, d), DEVICE)
}
fn gather(rows: &[Row]) -> Result<(T, T, T)> {
    let ids = |v: Vec<u32>| T::from_vec(v, rows.len(), DEVICE);
    let mut ctx = vec![];
    for r in rows {
        ctx.extend([(1000. / r.t - 3.3) as f32, 1f32]);
    }
    Ok((
        ids(rows.iter().map(|r| r.s as u32).collect())?,
        ids(rows.iter().map(|r| r.b as u32).collect())?,
        T::from_vec(ctx, (rows.len(), 2), DEVICE)?,
    ))
}
pub fn run(db: &Data) -> Result<()> {
    let train: Vec<_> = db
        .pure
        .iter()
        .copied()
        .filter(|r| db.train(r.fold))
        .collect();
    let test: Vec<_> = db
        .pure
        .iter()
        .copied()
        .filter(|r| !db.train(r.fold))
        .collect();
    let y = T::from_vec(
        train.iter().map(|r| (r.y + 2.) as f32).collect(),
        (train.len(), 1),
        DEVICE,
    )?;
    let a = gather(&train)?;
    let b = gather(&test)?;
    let steric = super::model::steric(db)?;
    let mut result = Map::new();
    for (ii, kind) in ["atoms", "message", "product", "volume"].iter().enumerate() {
        let start = Instant::now();
        let d = if ii == 0 { D } else { D * 2 };
        let mut x = vec![];
        let mut owner = vec![];
        let mut scale = vec![];
        let mut cov = vec![];
        for (i, m) in db.mol.iter().enumerate() {
            let v = if m.fp.is_some() {
                atoms(&m.raw, ii > 0)?
            } else {
                vec![]
            };
            scale.push(1. / (v.len().max(1) as f32).sqrt());
            for r in v {
                owner.push(i as u32);
                x.extend(r);
            }
            let u = steric.get(&i).copied().unwrap_or([0.; 5]);
            cov.extend([
                u[0] as f32 / 250.,
                u[2] as f32 / 120.,
                u[3] as f32 / 6.,
                steric.contains_key(&i) as u8 as f32,
            ]);
        }
        let nm = db.mol.len();
        let owner = T::from_vec(owner, x.len() / d, DEVICE)?;
        let x = T::from_vec(x, (owner.elem_count(), d), DEVICE)?;
        let scale = T::from_vec(scale, (nm, 1), DEVICE)?;
        let cov = T::from_vec(cov, (nm, 4), DEVICE)?;
        let h = if ii == 3 { H + 4 } else { H };
        let weights = vec![
            mat(d, H, 711)?,
            mat(h * (if ii >= 2 { 3 } else { 2 }) + 2, 32, 721)?,
            mat(32, 1, 731)?,
        ];
        let mut opt = AdamW::new(
            weights.clone(),
            ParamsAdamW {
                lr: 0.014,
                weight_decay: 0.002,
                ..Default::default()
            },
        )?;
        let apply = |(l, r, t): &(T, T, T)| -> candle_core::Result<T> {
            let z = x.matmul(&weights[0])?.tanh()?;
            let mut enc = T::zeros((nm, H), DType::F32, DEVICE)?
                .index_add(&owner, &z, 0)?
                .broadcast_mul(&scale)?;
            if ii == 3 {
                enc = T::cat(&[&enc, &cov], 1)?
            }
            let u = enc.index_select(l, 0)?;
            let v = enc.index_select(r, 0)?;
            let pair = if ii >= 2 {
                T::cat(&[&u, &v, &(&u * &v)?, t], 1)?
            } else {
                T::cat(&[&u, &v, t], 1)?
            };
            pair.matmul(&weights[1])?.tanh()?.matmul(&weights[2])
        };
        for _ in 0..140 {
            let loss = (&apply(&a)? - &y)?.sqr()?.mean_all()?;
            opt.backward_step(&loss)?;
        }
        let trained = start.elapsed().as_secs_f64();
        let z = apply(&b)?.flatten_all()?.to_vec1::<f32>()?;
        let path = format!("{}/{}.safetensors", db.raw, kind);
        let ww: std::collections::HashMap<_, _> = weights
            .iter()
            .enumerate()
            .map(|(i, w)| (format!("W{i}"), w.as_tensor().clone()))
            .collect();
        candle_core::safetensors::save(&ww, &path)?;
        let meta = format!("{}/{}.version.json", db.raw, kind);
        let tag = json!({"schema":2,"network":kind,"features":"chemical16","hidden":H,"split":fs::read_to_string(format!("{ROOT}/split.sha256"))?.trim(),"fold":db.test,"sha256":format!("{:x}",Sha256::digest(fs::read(&path)?))});
        save(&meta, &tag)?;
        validate_tag(&fs::read_to_string(meta)?, &tag)?;
        let ww = candle_core::safetensors::load(path, DEVICE)?;
        for (i, w) in weights.iter().enumerate() {
            w.set(&ww[&format!("W{i}")])?;
        }
        ensure!(z == apply(&b)?.flatten_all()?.to_vec1::<f32>()?);
        let points = test
            .iter()
            .zip(z)
            .map(|(r, p)| Point::new(r, p as f64 - 2., 1.))
            .collect();
        result.insert(kind.to_string(), points);
        eprintln!(
            "{kind} fit {trained:.4}, reload and predict {:.4}",
            start.elapsed().as_secs_f64() - trained
        );
    }
    dump(db, "graph", &result, "atoms")?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orientation() {
        let mut a = atoms("CCO", true).unwrap();
        let mut b = atoms("OCC", true).unwrap();
        a.sort_by(|x, y| x.partial_cmp(y).unwrap());
        b.sort_by(|x, y| x.partial_cmp(y).unwrap());
        assert_eq!(a, b);
    }
}
fn validate_tag(s: &str, expected: &V) -> Result<()> {
    let tag: V = serde_json::from_str(s)?;
    ensure!(
        tag["schema"] == 2 && tag == *expected,
        "incompatible checkpoint"
    );
    Ok(())
}
#[test]
fn rejects_old_weights() {
    assert!(validate_tag(r#"{"schema":1}"#, &json!({"schema":2})).is_err());
}
