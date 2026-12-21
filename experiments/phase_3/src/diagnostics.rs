use super::*;
pub fn run() -> Result<()> {
    let mut out = Map::new();
    for task in ["cold", "middle"] {
        let v = rows(&format!("{RAW}/final/temp2_{task}.csv"))?;
        let inverses = v
            .iter()
            .filter(|r| &r[0] == "inverse")
            .map(|r| Ok((r[1].to_string(), r[5].parse::<f64>()?)))
            .collect::<Result<Map<_, _>>>()?;
        for method in ["constant", "distance", "disagreement"] {
            let mut err = vec![];
            for r in v.iter().filter(|r| &r[0] == "direct") {
                let p = r[5].parse::<f64>()?;
                let scale = match method {
                    "constant" => 1.,
                    "distance" => r[6].parse()?,
                    _ => 0.03 + (p - inverses[&r[1]]).abs(),
                };
                err.push(Error {
                    g: r[2].parse()?,
                    cal: r[3].parse()?,
                    e: (p - r[4].parse::<f64>()?).abs(),
                    scale,
                });
            }
            out.insert(format!("{task}_{method}"), calibrated(&err, 0.5));
        }
    }
    let mut cost = Map::new();
    let mut best = Map::new();
    for r in rows(&format!("{RAW}/final/menus.csv"))? {
        let y = r[12].parse::<f64>()?;
        if y >= 0.75 {
            let m = r[9].parse::<f64>()? / y;
            cost.insert((r[0].to_owned(), r[2].to_owned()), m);
            let x = best.entry(r[0].to_owned()).or_insert(m);
            *x = x.min(m);
        }
    }
    let mut excess = Map::<_, Vec<_>>::new();
    let mut groups = Map::<_, Set<_>>::new();
    for r in rows(&format!("{TRACE}/decisions.csv"))? {
        if !r[6].is_empty() {
            groups
                .entry(r[0].to_string())
                .or_default()
                .insert(r[2].to_string());
        }
        if &r[8] == "true" {
            let v = cost[&(r[1].to_string(), r[6].to_string())] / best[&r[1]] - 1.;
            excess.entry(r[0].to_string()).or_default().push(v);
        }
    }
    for (s, v) in excess {
        let n = groups[&s].len();
        out.insert(s,json!({"valid":v.len(),"minimum_hits":v.iter().filter(|&&x|x==0.).count(),"mean_relative_excess":mean(&v),"selected_groups":n,"zero_failure_upper_if_iid_groups":1.-0.05f64.powf(1./n as f64)}));
    }
    save("diagnostics", out)
}
