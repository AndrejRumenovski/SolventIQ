//! Compare published tasks with independently regenerated instances. Never train on task data.
use anyhow::{ensure, Result};
use csv::{Reader, StringRecord};
use solventiq_core::PURE;
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fs::File,
    io::Read,
};
fn equal(a: &str, b: &str) -> bool {
    a == b || matches!((a.parse::<f64>(), b.parse::<f64>()),(Ok(x),Ok(y)) if (x-y).abs()<1e-10)
}
fn load(src: impl Read) -> Result<(StringRecord, Map<String, StringRecord>)> {
    let mut r = Reader::from_reader(src);
    let h = r.headers()?.clone();
    let mut out = Map::new();
    for rec in r.records() {
        let r = rec?;
        ensure!(out.insert(r[0].to_string(), r).is_none());
    }
    Ok((h, out))
}
fn key(r: &StringRecord, doi: usize) -> (String, String, String, u64, u64) {
    (
        r[doi].trim().to_lowercase(),
        r[0].into(),
        r[3].into(),
        r[1].parse::<f64>().unwrap().to_bits(),
        r[4].parse::<f64>().unwrap().to_bits(),
    )
}
fn main() -> Result<()> {
    let mut pure = Set::new();
    let mut dois = Set::new();
    for r in Reader::from_path(PURE)?.records() {
        let v = key(&r?, 12);
        dois.insert(v.0.clone());
        pure.insert(v);
    }
    let mut n = 0;
    let mut overlap = 0;
    for r in Reader::from_path("data/raw/15094979/BigSolDBv2.0.csv")?.records() {
        n += 1;
        overlap += usize::from(pure.contains(&key(&r?, 11)));
    }
    std::fs::write(
        "reference/solubench/v20.json",
        format!(r#"{{"v2_rows":{n},"matching_v22":{overlap}}}"#),
    )?;
    let mut a = zip::ZipArchive::new(File::open(
        "data/raw/solubench/4ea06a4ef87859c52117cc4afee382402e82584c.zip",
    )?)?;
    let names = a.file_names().map(str::to_owned).collect::<Vec<_>>();
    let mut w = csv::Writer::from_path("reference/solubench/replay.csv")?;
    w.write_record([
        "task",
        "published",
        "regenerated",
        "matching_inputs_and_labels",
        "matching_labels_at_id",
        "papers",
        "shared_v22_dois",
        "loco_submitted",
        "loco_correct",
        "loco_acc_all",
        "uniform_chance",
        "first_option",
        "alternating_BA",
        "archived_loco_rows",
        "loco_label_diff_at_id",
        "same_chemical_prompt_unordered",
    ])?;
    for i in 1..=4 {
        let path = names
            .iter()
            .find(|p| p.contains(&format!("/data/task{i}_")) && p.ends_with("csv"))
            .unwrap();
        let (h, raw) = load(a.by_name(path)?)?;
        let (h2, generated) = load(File::open(format!(
            "data/processed/solubench/data/{}",
            path.rsplit('/').next().unwrap()
        ))?)?;
        ensure!(h == h2);
        let path = names
            .iter()
            .find(|p| p.ends_with(&format!("/ML_baseline/task{i}_loco_results.csv")))
            .unwrap();
        let (ph, pred) = load(a.by_name(path)?)?;
        let col = |n: &str| h.iter().position(|v| v == n).unwrap();
        let pc = ph.iter().position(|v| v.starts_with("pred_loco")).unwrap();
        let (mut same, mut answers, mut correct, mut submits, mut always, mut alt, mut random) =
            (0, 0, 0, 0, 0, 0, 0.);
        let mut papers = Set::new();
        let mut label_diff = 0;
        let mut matched = 0;
        let identity = |r: &StringRecord| {
            let mut terms: Vec<_> = match i {
                1 => vec![&r[4], &r[5]],
                2 => r[9].split(';').collect(),
                3 => vec![],
                _ => vec![&r[3], &r[4]],
            };
            terms.sort();
            match i {
                4 => format!("{}|{}|{:?}", &r[1], &r[2], terms),
                3 => format!(
                    "{}|{}|{}|{}|{}|{:.10}|{}",
                    &r[1],
                    &r[2],
                    &r[3],
                    &r[4],
                    &r[5],
                    r[6].parse::<f64>().unwrap(),
                    &r[9]
                ),
                _ => format!("{}|{}|{}|{:?}", &r[1], &r[2], &r[3], terms),
            }
        };
        let mut regenerated = Map::<String, usize>::new();
        for g in generated.values() {
            *regenerated.entry(identity(g)).or_default() += 1;
        }
        for p in pred.values() {
            submits += usize::from(!p[pc].is_empty());
            correct += usize::from(p[pc] == p[col("Answer")]);
        }
        for (id, r) in &raw {
            let answer = &r[col("Answer")];
            if let Some(g) = generated.get(id) {
                same += usize::from(r.iter().zip(g.iter()).enumerate().all(|(ix, (a, b))| {
                    &h[ix] == "canary"
                        || (a == b
                            || (a.split(';').count() == b.split(';').count()
                                && a.split(';').zip(b.split(';')).all(|(x, y)| equal(x, y))))
                }));
                answers += usize::from(answer == &g[col("Answer")]);
            }
            for j in if i == 4 {
                vec![col("DOI_A"), col("DOI_B")]
            } else {
                vec![col("DOI")]
            } {
                papers.insert(r[j].trim().to_lowercase());
            }
            label_diff += usize::from(pred.get(id).is_none_or(|p| &p[col("Answer")] != answer));
            let n = regenerated.entry(identity(r)).or_default();
            if *n > 0 {
                matched += 1;
                *n -= 1;
            }
            always += usize::from(answer == "A");
            let ordinal: usize = id.rsplit('-').next().unwrap().parse()?;
            alt += usize::from(answer == if ordinal % 2 == 1 { "B" } else { "A" });
            random += if i == 2 {
                1. / r[col("All_solvents")].split(';').count() as f64
            } else {
                0.5
            };
        }
        let d = raw.len() as f64;
        w.serialize((
            i,
            raw.len(),
            generated.len(),
            same,
            answers,
            papers.len(),
            papers.intersection(&dois).count(),
            submits,
            correct,
            correct as f64 / pred.len() as f64,
            random / d,
            always as f64 / d,
            alt as f64 / d,
            pred.len(),
            label_diff,
            matched,
        ))?;
    }
    w.flush()?;
    Ok(())
}
