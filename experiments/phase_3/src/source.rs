use super::*;
pub fn run() -> Result<()> {
    let mut o = csv::Writer::from_path(format!("{TRACE}/supplements.csv"))?;
    o.write_record(["pmc", "line", "solvent", "kelvin", "vol_pct", "ph", "x"])?;
    let mut d = Map::<_, Vec<_>>::new();
    let mut m = Set::new();
    let mut nr = 0;
    for (id, stop) in [("13304980", "Table S2."), ("13257483", "Table S4.")] {
        let txt = fs::read_to_string(format!("{TRACE}/{id}.txt"))?;
        let mut active = false;
        let mut name = "Water";
        let mut t: f64 = 278.15;
        let mut pct = "0";
        for (i, line) in txt.lines().enumerate() {
            let s = line.trim();
            if s.starts_with("Table S1.") {
                active = true
            }
            if !active {
                continue;
            }
            if s.starts_with(stop) {
                break;
            }
            let r = s.split_whitespace().collect::<Vec<_>>();
            if id == "13304980" {
                if [
                    "Water",
                    "Methanol",
                    "Ethanol",
                    "1-Propanol",
                    "2-Propanol",
                    "Acetone",
                    "Acetonitrile",
                    "Hexane",
                ]
                .contains(&s)
                {
                    name = s;
                }
                if r.len() == 5 && r[0].parse::<f64>().is_ok() {
                    let k = r[0].parse::<f64>()?;
                    let x = r[1].parse::<f64>()? * 1e-5;
                    ensure!(x > 0. && x < 1.);
                    d.entry(name.to_owned()).or_default().push((k, x.log10()));
                    o.serialize((id, i + 1, name, k, 0, "", x))?;
                }
            } else {
                if s.starts_with("T=") {
                    t = r[0][2..].parse()?;
                }
                if r.len() == 2 && r[0].ends_with('%') {
                    name = r[1];
                    pct = r[0].trim_end_matches('%');
                    t = 278.15;
                }
                if r.len() == 6 && r[0].parse::<f64>().is_ok() {
                    for j in [0, 3] {
                        let ph = r[j].parse::<f64>()?;
                        let x = r[j + 1].parse::<f64>()? * 1e-4;
                        ensure!(x > 0. && x < 1.);
                        m.insert((name.to_owned(), t.to_bits(), pct.to_owned(), ph.to_bits()));
                        nr += 1;
                        o.serialize((id, i + 1, name, t, pct, ph, x))?;
                    }
                }
            }
        }
    }
    o.flush()?;
    ensure!(
        d.len() == 8
            && d.values().all(|v| v.len() == 8
                && v.iter()
                    .enumerate()
                    .all(|(i, r)| r.0 == 278.15 + 5. * i as f64))
    );
    let mut out = Map::new();
    for (label, i, j) in [("cold", 0, 3), ("interior", 3, 0)] {
        let mut trace = vec![];
        for (name, v) in &d {
            let (tc, y) = v[i];
            let (ta, a) = v[j];
            let (tb, b) = v[7];
            let dx = (b - a) * (tc - ta) / (tb - ta);
            trace.push((name, [y, a, a + dx, a + dx * tb / tc]));
        }
        let mut scores = Map::new();
        for (j, key) in ["observed", "carry", "worksheet", "inverse"]
            .iter()
            .enumerate()
        {
            let best = trace
                .iter()
                .max_by(|a, b| a.1[j].total_cmp(&b.1[j]))
                .unwrap();
            scores.insert(key,json!({"mae":trace.iter().map(|a|(a.1[0]-a.1[j]).abs()).sum::<f64>()/8.,"hit":trace.iter().all(|a|a.1[0]<=best.1[0])}));
        }
        out.insert(label, scores);
        fs::write(
            format!("{TRACE}/article_{label}.json"),
            serde_json::to_vec(&trace)?,
        )?;
    }
    save(
        "source",
        json!({"daptomycin":out,"meropenem_rows":nr,"unique_meropenem":m.len()}),
    )
}
