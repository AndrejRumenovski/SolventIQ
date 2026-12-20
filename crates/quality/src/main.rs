//! Key-based forensic checks on pinned primary CSV releases. See research/quality.
use anyhow::{ensure, Result};
use csv::{StringRecord as Row, Writer};
use serde_json::json;
use sha2::{Digest, Sha256};
use solventiq_core::{fold, Components, MIX, PURE};
use std::{
    collections::{BTreeMap, HashMap as Map, HashSet as Set},
    fs,
};
const OUT: &str = "research/quality";
const B: &str = "data/raw/22648301/BigSolDBv2.2";
fn load(path: &str) -> Result<Vec<Row>> {
    let d = path.split('/').collect::<Vec<_>>();
    if d.len() == 4 && matches!(d[2], "22648301" | "18660057") {
        let hash = fs::read_to_string(format!("data/manifests/{}-{}.sha256", d[2], d[3]))?;
        let mut sha = Sha256::new();
        std::io::copy(&mut fs::File::open(path)?, &mut sha)?;
        ensure!(
            format!("{:x}", sha.finalize()) == hash.split_whitespace().next().unwrap(),
            "source changed: {path}"
        );
    }
    Ok(csv::Reader::from_path(path)?
        .records()
        .collect::<csv::Result<_>>()?)
}
fn source(r: &Row, m: bool) -> String {
    r[if m { 17 } else { 12 }].trim().to_lowercase()
}
fn num(r: &Row, i: usize) -> f64 {
    r[i].trim().parse::<f64>().unwrap_or(f64::NAN)
}
fn log_ok(x: f64, log: f64) -> bool {
    x > 0. && (x.log10() - log).abs() <= 1e-6
}
fn composition(a: f64, b: f64) -> bool {
    (0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b) && (a + b - 1.).abs() <= 1e-8
}
fn ordered<'a>(a: &'a str, b: &'a str, x: f64, y: f64) -> (&'a str, &'a str, u64, u64) {
    if a <= b {
        (a, b, x.to_bits(), y.to_bits())
    } else {
        (b, a, y.to_bits(), x.to_bits())
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Condition<'a> {
    solute: &'a str,
    a: &'a str,
    b: &'a str,
    basis: &'a str,
    fa: u64,
    fb: u64,
    t: u64,
}
impl<'a> Condition<'a> {
    fn new(r: &'a Row, m: bool, ep: bool) -> Self {
        let (a, b, fa, fb, basis) = if !m {
            (&r[3], "", 0, 0, "")
        } else if ep {
            (if num(r, 10) == 1. { &r[8] } else { &r[9] }, "", 0, 0, "")
        } else {
            let (a, b, u, v) = ordered(&r[8], &r[9], num(r, 10), num(r, 11));
            (a, b, u, v, &r[12])
        };
        Self {
            solute: &r[0],
            a,
            b,
            basis,
            fa,
            fb,
            t: num(r, 1).to_bits(),
        }
    }
}
#[derive(Default)]
struct Stats {
    n: usize,
    first: usize,
    lo: f64,
    hi: f64,
}
impl Stats {
    fn add(&mut self, x: f64, idx: usize) {
        if self.n == 0 {
            self.first = idx;
            self.lo = x;
            self.hi = x;
        }
        self.n += 1;
        self.lo = self.lo.min(x);
        self.hi = self.hi.max(x);
    }
    fn spread(&self) -> f64 {
        self.hi.log10() - self.lo.log10()
    }
}
type Counts = BTreeMap<String, usize>;
fn flag(c: &mut Counts, label: &str, yes: bool) {
    *c.entry(label.to_owned()).or_default() += usize::from(yes);
}
fn add_summary(
    w: &mut Writer<fs::File>,
    set: &str,
    key: &str,
    values: impl Iterator<Item = Stats>,
) -> Result<()> {
    let mut n = 0;
    let mut rep = 0;
    let mut extra = 0;
    let mut conflict = 0;
    let mut wide = 0;
    let mut worst = 0_f64;
    for g in values {
        n += 1;
        rep += usize::from(g.n > 1);
        extra += g.n - 1;
        conflict += usize::from(g.lo != g.hi);
        wide += usize::from(g.spread() > 0.3);
        worst = worst.max(g.spread());
    }
    w.serialize((set, key, n, rep, extra, conflict, wide, worst))?;
    Ok(())
}
#[derive(Default)]
struct Sample<'a> {
    n: usize,
    s: Set<&'a str>,
    v: Set<&'a str>,
    sys: Set<(&'a str, &'a str, &'a str)>,
    doi: Set<&'a str>,
    papersys: Set<(&'a str, &'a str, &'a str, &'a str)>,
    forms: Set<(&'a str, &'a str, &'a str)>,
    groups: Set<&'a str>,
    folds: [usize; 5],
}
impl<'a> Sample<'a> {
    fn add(&mut self, k: Condition<'a>, doi: &'a str, form: &'a str, comp: &'a str, f: usize) {
        self.n += 1;
        self.s.insert(k.solute);
        self.v.insert(k.a);
        if !k.b.is_empty() {
            self.v.insert(k.b);
        }
        self.sys.insert((k.solute, k.a, k.b));
        self.doi.insert(doi);
        self.papersys.insert((doi, k.solute, k.a, k.b));
        if !form.is_empty() {
            self.forms.insert((doi, k.solute, form));
        }
        self.groups.insert(comp);
        self.folds[f] += 1;
    }
    fn dump(&self, name: &str, w: &mut Writer<fs::File>) -> Result<()> {
        w.serialize((
            name,
            self.n,
            self.s.len(),
            self.v.len(),
            self.sys.len(),
            self.doi.len(),
            self.papersys.len(),
            self.forms.len(),
            "unknown",
            self.groups.len(),
            self.folds[0],
            self.folds[1],
            self.folds[2..].iter().sum::<usize>(),
        ))?;
        Ok(())
    }
}
fn main() -> Result<()> {
    let p = load(PURE)?;
    let m = load(MIX)?;
    let methods = load(&format!("{B}_methods.csv"))?;
    let forms = load(&format!("{B}_solid_forms.csv"))?;
    let pure_graph = Components::read_pure()?;
    let chemistry = load("research/identity/molecule_validation_results.csv")?;
    let valid = chemistry
        .iter()
        .filter(|r| &r[9] == "ok")
        .map(|r| &r[0])
        .collect::<Set<_>>();
    ensure!(!valid.is_empty(), "missing chemistry validations");
    let mut graph = Components::default();
    let articles: [Vec<String>; 2] = [&p, &m].map(|rr| {
        rr.iter()
            .map(|r| {
                let d = source(r, r.len() == 19);
                graph.add(&r[0], &d);
                d
            })
            .collect()
    });
    let mut meth: Map<String, Vec<&Row>> = Map::new();
    let mut fm: Map<_, Vec<&Row>> = Map::new();
    for r in &methods {
        meth.entry(r[0].trim().to_lowercase()).or_default().push(r);
    }
    for r in &forms {
        fm.entry((r[0].trim().to_lowercase(), &r[2], &r[3]))
            .or_default()
            .push(r);
    }
    let mut metrics = serde_json::Map::new();
    let mut group_csv = Writer::from_path(format!("{OUT}/independent_sample_counts.csv"))?;
    group_csv.write_record([
        "subset",
        "rows",
        "solute_strings",
        "solvent_strings",
        "systems",
        "publications",
        "publication_systems",
        "labelled_article_solute_forms",
        "batches",
        "joint_components",
        "test_rows",
        "cal_rows",
        "train_rows",
    ])?;
    let mut dup = Writer::from_path(format!("{OUT}/duplicate_analysis.csv"))?;
    dup.write_record([
        "subset",
        "key",
        "distinct_keys",
        "repeated_keys",
        "rows_after_first",
        "keys_different_x",
        "keys_range_gt_0.3_log10x",
        "max_range_log10x",
    ])?;
    let mut quarantine = Writer::from_path(format!("{OUT}/quarantine_manifest.csv"))?;
    quarantine.write_record([
        "subset",
        "first_failed_rule",
        "count",
        "example_1based_ordinals",
    ])?;
    let mut pp: Set<_> = Set::new();
    let mut pp_with_doi = Set::new();
    let mut pp_x = Set::new();
    let mut pp_doi_x = Set::new();
    let mut previous = Set::new();
    let mut previous_sol = Set::new();
    let mut gamma_keys = Set::new();
    let mut conflicts = Writer::from_path(format!("{OUT}/source_conflicts.csv"))?;
    conflicts.write_record([
        "subset",
        "ordinal",
        "article",
        "first_ordinal",
        "n_in_group",
        "min_x",
        "max_x",
    ])?;
    fs::create_dir_all("data/quarantine/quality")?;
    for (id, rr) in [&p, &m].into_iter().enumerate() {
        let mix = id == 1;
        let name = if mix { "mixture" } else { "pure" };
        let mut pure_only = Sample::default();
        let mut all = Sample::default();
        let mut admitted = Sample::default();
        let mut interior = Sample::default();
        let mut ends = Sample::default();
        let mut mass = Sample::default();
        let mut mole = Sample::default();
        let mut counts = Counts::new();
        let mut mask =
            Writer::from_path(format!("{OUT}/admissible_benchmark_datasets/{name}.csv"))?;
        mask.write_record(["ordinal", "joint_fold"])?;
        let mut rejects = Writer::from_path(format!("data/quarantine/quality/{name}.csv"))?;
        rejects.write_record(["ordinal", "first_failed_rule"])?;
        let mut failures = BTreeMap::new();
        let mut source_key: Map<_, Stats> = Map::new();
        let mut phys: Map<_, Stats> = Map::new();
        let mut endpoint_key: Map<_, Stats> = Map::new();
        let mut endpoint_phys: Map<_, Stats> = Map::new();
        let mut ordered_keys = Set::new();
        let mut ordered_named = Set::new();
        let mut unordered_named = Set::new();
        let mut pairs = Set::new();
        let mut ordered_pairs = Set::new();
        let mut pairs_named = Set::new();
        let mut ordered_pairs_named = Set::new();
        let mut cas: Map<&str, Set<&str>> = Map::new();
        let mut cid: Map<&str, Set<&str>> = Map::new();
        let mut names: Map<&str, Set<&str>> = Map::new();
        let mut tmin = f64::INFINITY;
        let mut tmax = 0_f64;
        let mut xmax = 0_f64;
        let mut xmin = f64::INFINITY;
        for (i, r) in rr.iter().enumerate() {
            let doi = articles[id][i].as_str();
            let form = if mix { "" } else { &r[13] };
            let ep = mix && &r[18] == "True";
            let k = Condition::new(r, mix, ep);
            let x = num(r, if mix { 2 } else { 4 });
            if ep {
                endpoint_key.entry((k, doi)).or_default().add(x, i);
                endpoint_phys.entry(k).or_default().add(x, i);
            } else {
                source_key.entry((k, doi, form)).or_default().add(x, i);
                phys.entry(k).or_default().add(x, i);
            }
        }
        let mut seen_sub = Set::new();
        for (i, r) in rr.iter().enumerate() {
            let doi = articles[id][i].as_str();
            let form = if mix { "" } else { &r[13] };
            let ep = mix && &r[18] == "True";
            let x = num(r, if mix { 2 } else { 4 });
            let t = num(r, 1);
            let k = Condition::new(r, mix, ep);
            let raw = Condition::new(r, mix, false);
            let comp = graph.key(k.solute);
            let f = fold(comp) as usize;
            tmin = tmin.min(t);
            tmax = tmax.max(t);
            xmin = xmin.min(x);
            xmax = xmax.max(x);
            all.add(raw, doi, form, comp, f);
            if !mix {
                let g = pure_graph.key(k.solute);
                let pf = fold(g) as usize;
                pure_only.add(raw, doi, form, g, pf);
                flag(
                    &mut counts,
                    "test_to_other_on_joint_graph",
                    pf == 0 && f != 0,
                );
                flag(
                    &mut counts,
                    "other_to_test_on_joint_graph",
                    pf != 0 && f == 0,
                );
            }
            let bad_x = !(x > 0. && x < 1.);
            let bad_t = !(t > 0. && t.is_finite());
            let bad_log = !log_ok(x, num(r, if mix { 3 } else { 7 }));
            flag(&mut counts, "invalid_x", bad_x);
            flag(&mut counts, "invalid_T", bad_t);
            flag(&mut counts, "x_ge_half", x >= 0.5);
            flag(&mut counts, "logx_mismatch", bad_log);
            flag(
                &mut counts,
                "alternate_missing_or_log_mismatch",
                !log_ok(
                    num(r, if mix { 4 } else { 5 }),
                    num(r, if mix { 5 } else { 6 }),
                ),
            );
            let alt = num(r, if mix { 4 } else { 5 });
            let alt_log = num(r, if mix { 5 } else { 6 });
            flag(
                &mut counts,
                "alternate_missing",
                !alt.is_finite() || !alt_log.is_finite(),
            );
            flag(
                &mut counts,
                "alternate_finite_mismatch_gt_0.001",
                (alt.log10() - alt_log).abs() > 0.001,
            );
            flag(
                &mut counts,
                "alternate_finite_mismatch_gt_0.01",
                (alt.log10() - alt_log).abs() > 0.01,
            );
            let stats = if ep {
                &endpoint_key[&(k, doi)]
            } else {
                &source_key[&(k, doi, form)]
            };
            if stats.lo != stats.hi {
                conflicts.serialize((
                    if ep { "endpoints" } else { name },
                    i + 1,
                    doi,
                    stats.first + 1,
                    stats.n,
                    stats.lo,
                    stats.hi,
                ))?;
            }
            let salt = k.solute.contains('.') || raw.a.contains('.') || raw.b.contains('.');
            flag(&mut counts, "disconnected_any", salt);
            flag(&mut counts, "missing_form_label", form.is_empty());
            let (ca, ci) = if mix {
                (&r[14], &r[15])
            } else {
                (&r[9], &r[10])
            };
            if !ca.is_empty() {
                cas.entry(ca).or_default().insert(k.solute);
            }
            if !ci.is_empty() {
                cid.entry(ci).or_default().insert(k.solute);
            }
            let mut reason = if bad_x || bad_t || bad_log {
                "invalid_measurement"
            } else {
                ""
            };
            let mut hold = |cond: bool, msg| {
                if cond && reason.is_empty() {
                    reason = msg;
                }
            };
            if !mix {
                names.entry(&r[2]).or_default().insert(k.a);
                pp.insert(k);
                pp_with_doi.insert((k, doi));
                pp_x.insert((k, x.to_bits()));
                pp_doi_x.insert((k, doi, x.to_bits()));
                gamma_keys.insert((k, doi, form, x.to_bits()));
                previous.insert(doi);
                previous_sol.insert(k.solute);
                let method = meth.get(doi).filter(|v| v.len() == 1).map(|v| v[0]);
                let solid = fm
                    .get(&(doi.to_owned(), k.solute, form))
                    .filter(|v| v.len() == 1)
                    .map(|v| v[0]);
                let eq = method.is_some_and(|q| &q[1] == "equilibrium");
                let controlled =
                    solid.is_some_and(|q| &q[7] == "xrd_before_after" && &q[8] == "none");
                let above = solid.is_some_and(|q| t >= num(q, 10));
                flag(&mut counts, "unresolved_method", method.is_none());
                flag(&mut counts, "unresolved_form_join", solid.is_none());
                flag(&mut counts, "equilibrium", eq);
                flag(&mut counts, "before_after_xrd_no_change", controlled);
                flag(
                    &mut counts,
                    "phase_not_checked",
                    solid.is_some_and(|q| &q[8] == "not_checked"),
                );
                flag(
                    &mut counts,
                    "reported_phase_change",
                    solid.is_some_and(|q| !matches!(&q[8], "none" | "not_checked")),
                );
                flag(
                    &mut counts,
                    "replicate_count_present",
                    method.is_some_and(|q| !q[9].is_empty()),
                );
                flag(
                    &mut counts,
                    "pressure_missing",
                    method.is_none_or(|q| q[8].is_empty()),
                );
                flag(&mut counts, "T_at_or_above_reported_Tm", above);
                flag(
                    &mut counts,
                    "melting_point_missing",
                    solid.is_none_or(|q| !num(q, 10).is_finite()),
                );
                hold(!eq, "protocol_not_confirmed_equilibrium");
                hold(!controlled, "no_unique_before_after_xrd_without_change");
                hold(above, "at_or_above_melting_point");
                hold(form.is_empty(), "form_not_labelled");
            } else {
                let (a, b) = (&r[8], &r[9]);
                let (n1, n2) = (&r[6], &r[7]);
                let (u, v) = (num(r, 10), num(r, 11));
                names.entry(n1).or_default().insert(a);
                names.entry(n2).or_default().insert(b);
                ordered_keys.insert((k.solute, a, b));
                ordered_named.insert((k.solute, n1, n2));
                unordered_named.insert((k.solute, n1.min(n2), n1.max(n2)));
                pairs.insert((raw.a, raw.b));
                ordered_pairs.insert((a, b));
                pairs_named.insert((n1.min(n2), n1.max(n2)));
                ordered_pairs_named.insert((n1, n2));
                let bad_comp = !composition(u, v) || a == b || !matches!(&r[12], "mole" | "mass");
                let bad_ep = ep != (u == 0. || u == 1. || v == 0. || v == 1.);
                flag(&mut counts, "invalid_composition", bad_comp);
                flag(&mut counts, "endpoint_flag_mismatch", bad_ep);
                flag(
                    &mut counts,
                    "shared_pure_publication",
                    previous.contains(doi),
                );
                flag(
                    &mut counts,
                    "shared_pure_solute",
                    previous_sol.contains(k.solute),
                );
                hold(bad_comp || bad_ep, "invalid_binary");
                hold(ep, "endpoint");
                if ep {
                    ends.add(k, doi, form, comp, f);
                    flag(&mut counts, "endpoint_condition_in_pure", pp.contains(&k));
                    flag(
                        &mut counts,
                        "endpoint_condition_doi_in_pure",
                        pp_with_doi.contains(&(k, doi)),
                    );
                    flag(
                        &mut counts,
                        "endpoint_condition_x_in_pure",
                        pp_x.contains(&(k, x.to_bits())),
                    );
                    flag(
                        &mut counts,
                        "endpoint_condition_x_doi_in_pure",
                        pp_doi_x.contains(&(k, doi, x.to_bits())),
                    );
                } else {
                    interior.add(k, doi, form, comp, f);
                }
            }
            let placeholder = raw.a == "-" || raw.b == "-";
            flag(&mut counts, "placeholder_solvent", placeholder);
            flag(
                &mut counts,
                "placeholder_endpoint_match_pure_doi_x",
                ep && k.a == "-" && pp_doi_x.contains(&(k, doi, x.to_bits())),
            );
            hold(placeholder, "placeholder_solvent");
            hold(
                !valid.contains(k.solute)
                    || !valid.contains(raw.a)
                    || (mix && !valid.contains(raw.b)),
                "identity_review",
            );
            hold(salt, "multi_fragment");
            if !ep {
                let g = &source_key[&(k, doi, form)];
                hold(g.lo != g.hi, "within_source_disagreement");
                hold(g.first != i, "within_source_repeat");
                hold(phys[&k].n > 1, "shared_condition_review");
            }
            if !reason.is_empty() {
                rejects.serialize((i + 1, reason))?;
                let (n, v) = failures.entry(reason).or_insert((0, Vec::new()));
                *n += 1;
                if v.len() < 4 {
                    v.push((i + 1).to_string());
                }
            } else {
                ensure!(seen_sub.insert(k));
                admitted.add(k, doi, form, comp, f);
                mask.serialize((i + 1, f))?;
                if mix {
                    if k.basis == "mass" {
                        mass.add(k, doi, form, comp, f);
                    } else {
                        mole.add(k, doi, form, comp, f);
                    }
                }
            }
        }
        mask.flush()?;
        rejects.flush()?;
        for (rule, (count, ex)) in failures {
            quarantine.serialize((name, rule, count, ex.join("|")))?;
        }
        if !mix {
            pure_only.dump("pure_P2_single_release_graph", &mut group_csv)?;
        }
        all.dump(name, &mut group_csv)?;
        admitted.dump(&format!("{name}_admitted"), &mut group_csv)?;
        add_summary(
            &mut dup,
            name,
            "source_form_condition",
            source_key.into_values(),
        )?;
        add_summary(&mut dup, name, "condition", phys.into_values())?;
        if mix {
            interior.dump("mixture_interior", &mut group_csv)?;
            ends.dump("endpoints_as_pure", &mut group_csv)?;
            mass.dump("admitted_mass", &mut group_csv)?;
            mole.dump("admitted_mole", &mut group_csv)?;
            add_summary(
                &mut dup,
                "endpoints",
                "source_condition",
                endpoint_key.into_values(),
            )?;
            add_summary(
                &mut dup,
                "endpoints",
                "condition",
                endpoint_phys.into_values(),
            )?;
            metrics.insert("normalization".into(),json!({"ordered_smiles_systems":ordered_keys.len(),"ordered_name_systems":ordered_named.len(),"unordered_name_systems":unordered_named.len(),"unordered_smiles_pairs":pairs.len(),"ordered_smiles_pairs":ordered_pairs.len(),"ordered_name_pairs":ordered_pairs_named.len(),"unordered_name_pairs":pairs_named.len(),"shared_articles":all.doi.intersection(&previous).count(),"shared_solutes":all.s.intersection(&previous_sol).count()}));
        }
        metrics.insert(name.into(),json!({"row_counts":counts,"min_t":tmin,"max_t":tmax,"min_x":xmin,"max_x":xmax,"cas_many_solutes":cas.values().filter(|v|v.len()>1).count(),"cid_many_solutes":cid.values().filter(|v|v.len()>1).count(),"solvent_names":names.len(),"names_many_solvents":names.values().filter(|v|v.len()>1).count()}));
    }
    let mut derived = Counts::new();
    for r in load(&format!("{B}_gamma.csv"))? {
        let key = Condition {
            solute: &r[1],
            a: &r[5],
            b: "",
            basis: "",
            fa: 0,
            fb: 0,
            t: num(&r, 6).to_bits(),
        };
        flag(
            &mut derived,
            "gamma_matched_pure",
            gamma_keys.contains(&(key, &r[0], &r[3], num(&r, 7).to_bits())),
        );
        flag(&mut derived, "gamma_total", true);
        let form = fm
            .get(&(r[0].to_owned(), &r[1], &r[3]))
            .and_then(|rows| rows.first());
        flag(
            &mut derived,
            "gamma_phase_not_checked",
            form.is_some_and(|s| &s[8] == "not_checked"),
        );
        flag(
            &mut derived,
            "gamma_T_at_or_above_Tm",
            num(&r, 6) >= num(&r, 8),
        );
        flag(&mut derived, "gamma_non_DSC_fusion", &r[11] != "DSC");
        flag(
            &mut derived,
            "gamma_relation_error",
            ((num(&r, 13) / num(&r, 7)).ln() - num(&r, 15)).abs() > 1e-6,
        );
        flag(
            &mut derived,
            "gamma_without_before_after_xrd",
            &r[12] != "xrd_before_after",
        );
    }
    for r in load(&format!("{B}_densities.csv"))? {
        flag(&mut derived, "density_rows", true);
        flag(
            &mut derived,
            "density_whitespace",
            r[1].trim() != &r[1] || r[2].trim() != &r[2],
        );
        flag(
            &mut derived,
            "density_invalid",
            !(num(&r, 1) > 0. && num(&r, 2) > 0.),
        );
    }
    let mut aq = Set::new();
    for r in load("data/raw/extra/curated-solubility-dataset.csv")? {
        flag(&mut derived, "aqsol_rows", true);
        flag(
            &mut derived,
            "aqsol_shared_pure_solute",
            previous_sol.contains(&r[4]),
        );
        flag(&mut derived, "aqsol_sd_gt_half_log", num(&r, 6) > 0.5);
        flag(
            &mut derived,
            "aqsol_reused_inchikey",
            !aq.insert(r[3].to_owned()),
        );
    }
    let mut ids = Set::new();
    for r in load("data/raw/extra/18624099/SolCbio3Database_v1.csv")? {
        flag(&mut derived, "solcbio_rows", true);
        flag(
            &mut derived,
            "solcbio_reference_multiple_10_dot",
            r[5].matches("10.").count() > 1,
        );
        flag(
            &mut derived,
            "solcbio_duplicate_solute",
            !ids.insert(r[2].to_owned()),
        );
        flag(
            &mut derived,
            "solcbio_shared_pure_solute",
            previous_sol.contains(&r[2]),
        );
    }
    let mut amlodipine = csv::ReaderBuilder::new()
        .delimiter(b';')
        .flexible(true)
        .from_path("data/raw/extra/14771033/01.Solubility_amlodipine_summary.csv")?;
    for item in amlodipine.records().skip(1) {
        let r = item?;
        let vol = num(&r, 0);
        if !vol.is_finite() {
            break;
        }
        for j in 1..=10 {
            if num(&r, j).is_finite() {
                flag(&mut derived, "amlodipine_means", true);
                flag(
                    &mut derived,
                    "amlodipine_underestimated_means",
                    (j == 8 && vol >= 70.) || (j == 9 && vol >= 90.),
                );
            }
        }
    }
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(fs::File::open(
        "data/raw/extra/freesolv.tar.gz",
    )?));
    let mut free = Set::new();
    for item in archive.entries()? {
        let mut member = item?;
        if member
            .path()?
            .file_name()
            .is_some_and(|s| s == "database.txt")
        {
            let mut text = String::new();
            std::io::Read::read_to_string(&mut member, &mut text)?;
            for line in text
                .lines()
                .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            {
                let fields = line.split(';').map(str::trim).collect::<Vec<_>>();
                flag(&mut derived, "freesolv_rows", true);
                flag(
                    &mut derived,
                    "freesolv_default_uncertainty_note",
                    line.to_lowercase().contains("default"),
                );
                flag(
                    &mut derived,
                    "freesolv_duplicate_smiles",
                    !free.insert(fields[1].to_owned()),
                );
                flag(
                    &mut derived,
                    "freesolv_shared_pure_solute",
                    previous_sol.contains(fields[1]),
                );
            }
        }
    }
    conflicts.flush()?;
    metrics.insert("auxiliary".into(), json!(derived));
    quarantine.flush()?;
    dup.flush()?;
    group_csv.flush()?;
    fs::write(
        format!("{OUT}/checks.json"),
        serde_json::to_string_pretty(&metrics)?,
    )?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn physical() {
        assert!(composition(0., 1.));
        assert!(composition(0.2, 0.8));
        assert!(!composition(1.1, -0.1));
        assert!(!composition(0., f64::NAN));
        assert!(!composition(0.2, 0.7));
        assert!(log_ok(0.01, -2.));
        assert!(!log_ok(0.1, -2.));
    }
    #[test]
    fn order() {
        assert_eq!(ordered("O", "CC", 0.1, 0.9), ordered("CC", "O", 0.9, 0.1));
        assert_ne!(ordered("O", "CC", 0.1, 0.9), ordered("CC", "O", 0.1, 0.9));
    }
}
