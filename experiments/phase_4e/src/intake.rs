use super::*;
use calamine::{open_workbook_auto, Reader};
use std::io::Read;
const SIG: &str = "data/raw/phase_2/20672192";
pub fn ingest(d: &Data) -> Result<()> {
    for file in fs::read_dir("data/raw/phase_4e")? {
        let path = file?.path();
        if path.extension().and_then(|s| s.to_str()) != Some("xlsx") {
            continue;
        }
        let mut book = open_workbook_auto(&path)?;
        let sheet = book.worksheet_range("Sheet1")?;
        println!("{path:?} {:?} {:?}", sheet.start(), sheet.get_size());
        if sheet.height() == 78 {
            methyl(&sheet)?;
        } else {
            replicates(&sheet)?;
        }
    }
    audit(d)?;
    let keys = d.mol.iter().map(|m| &m.key).collect::<Set<_>>();
    let mut ids = Map::new();
    let mut counts = Map::new();
    for r in csv::Reader::from_path(format!("{SIG}/sigma_profile_index.csv"))?.records() {
        let r = r?;
        if r[10].len() == 27 && keys.contains(&r[10].to_owned()) {
            ids.insert(r[0].to_string(), r[10].to_string());
            *counts.entry(r[10].to_string()).or_insert(0) += 1;
        }
    }
    let mut sigma = Map::new();
    let mut full = Map::new();
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(fs::File::open(format!(
        "{SIG}/sigma_profiles_main_raw.tar.gz"
    ))?));
    let mut max: f64 = 0.;
    for entry in tar.entries()? {
        let mut f = entry?;
        let Some(key) = ids.get(f.path()?.file_stem().unwrap().to_str().unwrap()) else {
            continue;
        };
        if counts[key] > 1 {
            continue;
        }
        let mut s = String::new();
        f.read_to_string(&mut s)?;
        let mut l = s.lines();
        let h: serde_json::Value =
            serde_json::from_str(l.next().unwrap().strip_prefix("# meta: ").unwrap())?;
        let a = h["area [A^2]"].as_f64().unwrap();
        let v = h["volume [A^3]"].as_f64().unwrap();
        let mut sum = 0.;
        let mut x = vec![a, v, a / v];
        x.resize(12, 0.);
        let mut bins = 0;
        let mut profile = vec![a, v];
        for (i, line) in l
            .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
            .enumerate()
        {
            let mut p = line.split_whitespace();
            let z = p.next().unwrap().parse::<f64>()? * 1000.;
            let w = p.next().unwrap().parse::<f64>()? / a;
            ensure!((z + 25. - (i % 51) as f64).abs() < 1e-7 && w >= 0.);
            bins += 1;
            sum += w;
            profile.push(w);
            x[3 + i / 51] += w;
            x[6] += w * z.abs();
            x[7] += w * z * z;
            x[8] += w * (z - 8.4).max(0.);
            x[9] += w * (-z - 8.4).max(0.);
            x[10] += w * (z - 8.4).max(0.).powi(2);
            x[11] += w * (-z - 8.4).max(0.).powi(2);
        }
        ensure!(bins == 153 && a > 0. && v > 0.);
        max = max.max((sum - 1.).abs());
        if (sum - 1.).abs() < 1e-4 {
            profile[2..].iter_mut().for_each(|v| *v /= sum);
            full.insert(key.clone(), profile);
            ensure!(sigma.insert(key, x).is_none());
        }
    }
    println!(
        "Sigma matches {} unique keys {} loaded {} max area discrepancy {}",
        ids.len(),
        counts.len(),
        sigma.len(),
        max
    );
    fs::write(format!("{TRACE}/profiles.json"), serde_json::to_vec(&full)?)?;
    fs::write(format!("{TRACE}/sigma.json"), serde_json::to_vec(&sigma)?)?;
    Ok(())
}

type Sheet = calamine::Range<calamine::Data>;
fn val(s: &Sheet, r: usize, c: usize) -> Result<f64> {
    let v = s[(r, c)].to_string().parse::<f64>()?;
    ensure!(v.is_finite());
    Ok(v)
}
fn methyl(s: &Sheet) -> Result<()> {
    let mut w = csv::Writer::from_path(format!("{OUT}/dissolution.csv"))?;
    w.write_record("solvent,rate,task,row,actual_log_g_l,T_error,reciprocal_error".split(','))?;
    let mut measurements = csv::Writer::from_path(format!("{TRACE}/dissolution.csv"))?;
    measurements.write_record("row,solvent,rate_C_min,loading_g_l,Tdiss_K,sd_K,Te_C".split(','))?;
    for row in [3, 28, 53] {
        let sol = s[(row, 0)].to_string();
        for j in 2..=5 {
            let mut pts = vec![];
            for i in 0..4 {
                let n = row + i * 6;
                let rate = val(s, n + j, 0)?;
                ensure!(rate == val(s, row + j, 0)?);
                let c = s[(n + 1, 0)]
                    .to_string()
                    .strip_suffix(" g/l")
                    .unwrap()
                    .parse::<f64>()?;
                let k = val(s, n + j, 3)? + 273.15;
                measurements.serialize((
                    n + j + 2,
                    &sol,
                    rate,
                    c,
                    k,
                    val(s, n + j, 4)?,
                    s[(n + 6, 3)].to_string(),
                ))?;
                pts.push((k, c.log10(), n + j + 2));
            }
            if sol == "Kerosene" {
                continue;
            }
            pts.sort_by(|a, b| a.0.total_cmp(&b.0));
            ensure!(pts.windows(2).all(|w| w[0].0 < w[1].0));
            for (i, a, b) in [(1, 0, 3), (2, 0, 3), (0, 2, 3)] {
                let (t, y, line) = pts[i];
                let (l, u, _) = pts[a];
                let (h, v, _) = pts[b];
                let m = (v - u) * (t - l) / (h - l);
                w.serialize((
                    &sol,
                    val(s, row + j, 0)?,
                    if i == 0 { "cold" } else { "inside" },
                    line,
                    y,
                    u + m - y,
                    u + m * h / t - y,
                ))?;
            }
        }
    }
    Ok(())
}
fn replicates(s: &Sheet) -> Result<()> {
    ensure!(s[(0, 0)] == "0 wt% IA" && s[(1, 6)] == "Tdiss");
    let mut w = csv::Writer::from_path(format!("{OUT}/replicates.csv"))?;
    w.write_record("rate,loading_g_l,n,mean_dissolution_K,sample_sd_K".split(','))?;
    for i in 0..4 {
        let r = 3 + i * 5;
        for c in 6..10 {
            let mut x = vec![];
            for k in 0..5 {
                ensure!(val(s, r + k, 1)? == 1. + k as f64);
                x.push(val(s, r + k, c)? + 273.15);
            }
            let mu = avg(&x);
            w.serialize((
                val(s, r, 0)?,
                s[(2, c)].to_string(),
                x.len(),
                mu,
                (x.iter().map(|a| (a - mu).powi(2)).sum::<f64>() / 4.).sqrt(),
            ))?;
        }
    }
    Ok(())
}
fn audit(d: &Data) -> Result<()> {
    let keys = d
        .pure
        .iter()
        .map(|r| d.mol[r.s].block.as_str())
        .collect::<Set<_>>();
    let mut all = Set::new();
    let mut audit = csv::Writer::from_path(format!("{OUT}/bnn.csv"))?;
    audit.write_record(
        "solvent,rows,keys,connectivity,overlap_blocks,missing_T,duplicate_key_T,sources,nonkey"
            .split(','),
    )?;
    for b in ["acetone", "benzene", "ethanol", "water"] {
        let v = rows(&format!("{TRACE}/bnn/{b}.csv"))?;
        let mut ids = Set::new();
        let mut blocks = Set::new();
        let mut dup = Set::new();
        let mut src = Set::new();
        let mut missing = 0;
        let mut nonkey = 0;
        for r in &v {
            src.insert(&r[4]);
            missing += usize::from(r[3].parse::<f64>().is_err());
            ensure!(r[2].parse::<f64>()?.is_finite());
            if r[0].len() != 27 || !r[0].is_ascii() || r[0].as_bytes()[14] != b'-' {
                nonkey += 1;
                continue;
            }
            ids.insert(&r[0]);
            blocks.insert(&r[0][..14]);
            all.insert(r[0][..14].to_string());
            dup.insert((&r[0], &r[3]));
        }
        audit.serialize((
            b,
            v.len(),
            ids.len(),
            blocks.len(),
            blocks.intersection(&keys).count(),
            missing,
            v.len() - nonkey - dup.len(),
            src.len(),
            nonkey,
        ))?;
    }
    println!(
        "BNN union {} blocks, {} in eligible pure",
        all.len(),
        all.iter().filter(|b| keys.contains(b.as_str())).count()
    );
    let pure = rows(PURE)?;
    let mix = rows(MIX)?;
    for (cas, doi) in [
        ("112-61-8", "10.1021/acs.energyfuels.7b03212"),
        ("112-95-8", "10.1016/j.jcrysgro.2021.126470"),
        ("150-13-0", "10.1021/acs.cgd.7b00425"),
    ] {
        for (v, i, j) in [(&pure, 9, 12), (&mix, 14, 17)] {
            println!(
                "{cas} field {i} CAS {} DOI {}",
                v.iter().filter(|x| &x[i] == cas).count(),
                v.iter().filter(|x| norm(&x[j]) == doi).count()
            );
        }
    }
    Ok(())
}
