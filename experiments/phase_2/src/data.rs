use super::*;
pub fn rows(path: &str) -> Result<Vec<csv::StringRecord>> {
    Ok(csv::Reader::from_path(path)?
        .records()
        .collect::<csv::Result<_>>()?)
}
pub fn norm(s: &str) -> String {
    s.trim()
        .to_ascii_lowercase()
        .trim_start_matches("https://doi.org/")
        .trim_start_matches("doi:")
        .trim()
        .to_string()
}
pub fn mask(scope: &str) -> Result<Set<usize>> {
    rows(&format!(
        "research/quality/admissible_benchmark_datasets/{scope}.csv"
    ))?
    .iter()
    .map(|r| Ok(r[0].parse()?))
    .collect()
}
#[derive(Clone)]
pub struct Mol {
    pub raw: String,
    pub key: String,
    pub block: String,
    pub fp: Option<Features>,
    pub uncertain: bool,
    pub scaffold: String,
}
#[derive(Clone, Copy)]
pub struct Row {
    pub n: usize,
    pub s: usize,
    pub b: usize,
    pub group: usize,
    pub doc: usize,
    pub panel: usize,
    pub fold: u8,
    pub t: f64,
    pub y: f64,
    pub label: bool,
    pub quality: bool,
    pub strict: bool,
    pub ideal: Option<f64>,
    pub thermal: [f64; 2],
    pub form: usize,
    pub transition: bool,
    pub unsafe_t: bool,
    pub ambiguous: bool,
}
pub struct Data {
    pub mol: Vec<Mol>,
    pub ids: Map<String, usize>,
    pub pure: Vec<Row>,
    pub parts: Vec<(usize, u8)>,
    pub docs: Map<String, usize>,
    pub out: String,
    pub raw: String,
    pub test: u8,
}
impl Data {
    pub fn feat(&self, i: usize) -> &Features {
        self.mol[i].fp.as_ref().unwrap()
    }
    pub fn check(&mut self) -> Result<()> {
        let min = self.min_train();
        self.pure
            .retain(|r| r.fold == self.test || r.fold == 1 || r.fold >= min);
        Ok(())
    }
    pub fn min_train(&self) -> u8 {
        if self.test == 0 {
            2
        } else {
            3
        }
    }
    pub fn train(&self, f: u8) -> bool {
        f >= self.min_train()
    }
}
pub fn load(mode: &str) -> Result<Data> {
    let out = format!("{ROOT}/{mode}");
    let raw = format!("{RAW}/{mode}");
    fs::create_dir_all(&out)?;
    fs::create_dir_all(&raw)?;
    let scaffold: Map<_, _> = rows("benchmarks/frozen_protocols/scaffolds.csv")?
        .iter()
        .map(|r| (r[0].to_string(), r[1].to_string()))
        .collect();
    let mut mol = Vec::new();
    let mut ids = Map::new();
    for r in rows("research/identity/independent_reference.csv")? {
        let s = &r[0];
        let key = r[3].to_string();
        let block = key.split('-').next().unwrap().to_string();
        ids.insert(s.to_string(), mol.len());
        mol.push(Mol {
            raw: s.to_string(),
            fp: features(s).ok(),
            key,
            block,
            scaffold: scaffold.get(s).cloned().unwrap_or_default(),
            uncertain: &r[6] != "0" || s.contains('.'),
        });
    }
    let pure = rows(PURE)?;
    let mix = rows(MIX)?;
    let mut graph = Components::default();
    let mut docs = Map::new();
    let mut sol = Set::new();
    for (rec, j) in [(&pure, 12), (&mix, 17)] {
        for r in rec {
            let doi = norm(&r[j]);
            let n = docs.len();
            docs.entry(doi.clone()).or_insert(n);
            let s = ids[&r[0]];
            ensure!(!doi.is_empty() && mol[s].block.len() == 14);
            sol.insert(s);
            graph.add(&mol[s].block, &doi);
        }
    }
    let mut groups = Map::new();
    let parts: Vec<_> = mol
        .iter()
        .map(|m| {
            let rep = graph.key(&m.block);
            let n = groups.len();
            let g = *groups.entry(rep).or_insert(n);
            (g, solventiq_core::fold(&format!("SIQ2/v1/{rep}")) as u8)
        })
        .collect();
    let mut doc_f = Map::new();
    let mut seen = Map::new();
    let mut splits = csv::Writer::from_writer(Vec::new());
    splits.write_record(["scope", "ordinal", "group", "fold"])?;
    for (scope, rec, j) in [("pure", &pure, 12), ("mixture", &mix, 17)] {
        for (i, r) in rec.iter().enumerate() {
            let s = ids[&r[0]];
            let (g, f) = parts[s];
            let d = norm(&r[j]);
            ensure!(
                doc_f.insert(d, f).is_none_or(|x| x == f)
                    && seen.insert(&mol[s].key, f).is_none_or(|x| x == f)
            );
            splits.serialize((scope, i + 1, g, f))?;
        }
    }
    let assignment = splits.into_inner()?;
    let path = format!("{ROOT}/split.sha256");
    let digest = format!("{:x}", Sha256::digest(&assignment));
    if mode == "prepare" {
        if std::path::Path::new(&path).exists() {
            ensure!(fs::read_to_string(&path)?.trim() == digest)
        }
        fs::write(&path, format!("{digest}\n"))?;
        fs::write(format!("{RAW}/assignments.csv"), &assignment)?;
        let mut w = csv::Writer::from_path(format!("{ROOT}/partitions.csv"))?;
        w.write_record([
            "solute",
            "standard_key",
            "connectivity",
            "representative",
            "component",
            "fold",
        ])?;
        for s in &sol {
            let m = &mol[*s];
            w.serialize((
                &m.raw,
                &m.key,
                &m.block,
                graph.key(&m.block),
                parts[*s].0,
                parts[*s].1,
            ))?;
        }
    } else {
        ensure!(
            fs::read_to_string(path)?.trim() == digest,
            "assignment drift"
        )
    }
    let eq: Set<_> = rows("data/raw/22648301/BigSolDBv2.2_methods.csv")?
        .into_iter()
        .filter(|r| &r[1] == "equilibrium")
        .map(|r| norm(&r[0]))
        .collect();
    let mut forms = Map::new();
    for r in rows("data/raw/22648301/BigSolDBv2.2_solid_forms.csv")? {
        let k = (norm(&r[0]), r[2].to_string(), r[3].to_string());
        ensure!(forms.insert(k, r).is_none());
    }
    let strict = mask("pure")?;
    let mut flags = csv::Writer::from_writer(vec![]);
    flags.write_record([
        "ordinal",
        "unknown_form",
        "unresolved_solvent",
        "transition",
        "degradation_possible",
        "incompatible_temperature",
        "unverified_equilibrium",
        "identity_uncertain",
        "conflicting_repeat",
        "duplicate",
        "broad",
        "higher",
        "labelled",
        "dsc",
        "strict",
    ])?;
    let mut candidates = vec![];
    let mut by = Map::new();
    let mut panels = Map::new();
    let mut types = Map::new();
    for (i, r) in pure.iter().enumerate() {
        let s = ids[&r[0]];
        let b = ids[&r[3]];
        let doi = norm(&r[12]);
        let doc = docs[&doi];
        let label = !r[13].is_empty();
        let form = &forms[&(doi.clone(), r[0].to_string(), r[13].to_string())];
        let next = panels.len();
        let panel = *panels.entry((doc, s, r[13].to_string())).or_insert(next);
        let next = types.len();
        let typ = *types.entry(form[9].to_string()).or_insert(next);
        let t: f64 = r[1].parse()?;
        let x: f64 = r[4].parse()?;
        ensure!(t.is_finite() && t > 0. && x > 0. && x < 1.);
        let id = (panel, b, t.to_bits());
        let v = by.entry(id).or_insert((i, x, false));
        if v.1 != x {
            v.2 = true
        }
        let tm = form[10].trim().parse::<f64>().ok();
        let h = form[13].trim().parse::<f64>().ok();
        let decomp = form[12].trim().parse::<f64>().ok().is_some_and(|a| t >= a);
        let incompatible = tm.is_some_and(|a| t >= a);
        let transition = !matches!(&form[8], "none" | "not_checked" | "");
        let verified = eq.contains(&doi);
        let quality = verified
            && &form[7] == "xrd_before_after"
            && &form[8] == "none"
            && !incompatible
            && !decomp;
        let ideal = tm.zip(h).and_then(|(m, h)| {
            if !quality || &form[11] != "DSC" || &form[14] != "DSC" {
                return None;
            }
            Some(
                Fusion {
                    melting: Kelvin::new(m).ok()?,
                    heat: JoulePerMol::new(h * 1000.).ok()?,
                    delta_cp: DeltaCpJPerMolK::new(0.).ok()?,
                }
                .ln_activity(Kelvin::new(t).ok()?)
                .ok()?
                    / std::f64::consts::LN_10,
            )
        });
        let (group, fold) = parts[s];
        candidates.push((
            id,
            Row {
                n: i + 1,
                s,
                b,
                group,
                doc,
                panel,
                fold,
                t,
                y: x.log10(),
                label,
                quality,
                strict: strict.contains(&(i + 1)),
                ideal,
                thermal: [tm.unwrap_or(0.), h.unwrap_or(0.)],
                form: typ,
                transition,
                unsafe_t: incompatible || decomp,
                ambiguous: mol[s].uncertain || mol[b].uncertain,
            },
            verified,
            decomp,
            incompatible,
        ));
    }
    let mut curated = vec![];
    for (id, r, verified, decomp, incompatible) in candidates {
        let (first, _, conflict) = by[&id];
        let dup = first + 1 != r.n;
        let missing = mol[r.b].fp.is_none();
        let keep = !dup && !conflict && !missing && mol[r.s].fp.is_some();
        flags.serialize((
            r.n,
            !r.label,
            missing,
            r.transition,
            decomp,
            incompatible,
            !verified,
            r.ambiguous || missing || mol[r.s].fp.is_none(),
            conflict,
            dup,
            keep,
            keep && r.quality,
            keep && r.label,
            keep && r.ideal.is_some(),
            keep && r.strict,
        ))?;
        if keep {
            curated.push(r)
        }
    }
    if mode == "prepare" {
        fs::write(format!("{RAW}/flags.csv"), flags.into_inner()?)?;
        let mut w = csv::Writer::from_path(format!("{ROOT}/counts.csv"))?;
        w.write_record([
            "fold", "cohort", "rows", "solutes", "systems", "papers", "groups",
        ])?;
        for f in 0..5 {
            for kind in [
                "broad",
                "higher",
                "labelled",
                "strict",
                "dsc",
                "phase_change",
            ] {
                let v: Vec<_> = curated
                    .iter()
                    .filter(|r| {
                        r.fold == f
                            && match kind {
                                "higher" => r.quality,
                                "labelled" => r.label,
                                "strict" => r.strict,
                                "dsc" => r.ideal.is_some(),
                                "phase_change" => r.transition,
                                _ => true,
                            }
                    })
                    .collect();
                w.serialize((
                    f,
                    kind,
                    v.len(),
                    v.iter().map(|r| r.s).collect::<Set<_>>().len(),
                    v.iter().map(|r| (r.s, r.b)).collect::<Set<_>>().len(),
                    v.iter().map(|r| r.doc).collect::<Set<_>>().len(),
                    v.iter().map(|r| r.group).collect::<Set<_>>().len(),
                ))?;
            }
        }
        println!(
            "{} papers, {} raw solutes, {} connectivity blocks, {} retained pure",
            docs.len(),
            sol.len(),
            sol.iter().map(|&s| &mol[s].block).collect::<Set<_>>().len(),
            curated.len()
        );
    }
    Ok(Data {
        mol,
        ids,
        parts,
        docs,
        pure: curated,
        out,
        raw,
        test: if mode == "dev" { 2 } else { 0 },
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn doi() {
        assert_eq!(norm(" https://doi.org/10.1/Ab "), "10.1/ab");
    }
    #[test]
    fn mobile_hydrogen() {
        let key = |s: &str| {
            rows(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../research/identity/independent_reference.csv"
            ))
            .unwrap()
            .into_iter()
            .find(|r| &r[0] == s)
            .unwrap()[3]
                .to_string()
        };
        assert_eq!(key("N#CN=C(N)N"), key("N#CNC(=N)N"));
    }
}
