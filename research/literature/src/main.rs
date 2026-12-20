//! Rebuild the authorized main-table projection, never ingest the NC supplements.
use roxmltree::{Document, Node};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
};
const DEST: &str = "research/literature";
fn text(n: Node) -> String {
    n.descendants()
        .filter(|x| x.is_text())
        .map(|x| x.text().unwrap())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn parse_x(raw: &str, scale: f64) -> f64 {
    let m = raw
        .split('(')
        .next()
        .unwrap()
        .replace([' ', '\n'], "")
        .replace("×10", "e")
        .replace('−', "-");
    let x = m.parse::<f64>().unwrap() * scale;
    assert!(x > 0. && x < 1.);
    x
}
fn main() -> Result<(), Box<dyn Error>> {
    let mut seen = BTreeSet::new();
    for (src, k) in [
        ("data/raw/22648301/BigSolDBv2.2.csv", 12),
        ("data/raw/18660057/MixtureSolDB.csv", 17),
    ] {
        for r in csv::Reader::from_path(src)?.records() {
            seen.insert(r?[k].trim().to_lowercase());
        }
    }
    let mut out = csv::Writer::from_path(format!("{DEST}/literature_data.csv"))?;
    out.write_record("doi,pmcid,table_id,pdf_page,tbody_row,td_column,solute,solvent_1,solvent_2,fraction_1_solute_free,basis,T_K,p_kPa,raw_cell,scale,x_mole_fraction,uncertainty_x,method,category,duplicate_doi_in_primary,disposition".split(','))?;
    let mut per_article = BTreeMap::<String, usize>::new();
    let mut n = 0;
    let mut endpoint = 0;
    let mut polymer = 0;
    let mut same_doi = 0;
    let mut systems = BTreeSet::new();
    let mut locators = BTreeSet::new();
    for (pmcid, table, pp, solute, p, method, unc, want) in [
        (
            "PMC6767300",
            1,
            "4",
            "6-phenyl-pyridazin-3(2H)-one",
            100.,
            "shake flask HPLC UV",
            "relative 0.0161",
            60,
        ),
        (
            "PMC7696640",
            1,
            "3",
            "amygdalin",
            100.,
            "gravimetric",
            "relative 0.025",
            99,
        ),
        (
            "PMC8196874",
            1,
            "3",
            "trans-resveratrol",
            100.,
            "shake flask HPLC",
            "relative 0.017",
            30,
        ),
        (
            "PMC8196874",
            2,
            "3",
            "trans-resveratrol",
            100.,
            "shake flask HPLC",
            "relative 0.020",
            45,
        ),
        (
            "PMC8879539",
            1,
            "5",
            "temozolomide",
            100.,
            "static equilibrium HPLC",
            "relative 0.0160",
            50,
        ),
        (
            "PMC9268579",
            1,
            "4-5",
            "febuxostat",
            101.1,
            "shaking HPLC UV",
            "relative 0.013",
            60,
        ),
        (
            "PMC12980224",
            2,
            "4",
            "polyphenol",
            100.,
            "stirring UV-vis",
            "absolute 0.0005",
            12,
        ),
        (
            "PMC13470819",
            4,
            "3",
            "salicylic acid",
            95.2,
            "gravimetric",
            "relative 0.02",
            15,
        ),
    ] {
        let base = format!("data/raw/literature/{pmcid}.1/{pmcid}.1");
        let meta: Value = serde_json::from_slice(&fs::read(format!("{base}.json"))?)?;
        assert_eq!(meta["license_code"], "CC BY");
        assert_eq!(meta["is_retracted"], false);
        let doi = meta["doi"].as_str().unwrap();
        let overlap = seen.contains(&doi.to_lowercase());
        let src = fs::read_to_string(format!("{base}.xml"))?;
        let doc = Document::parse(&src[src.find("<article ").unwrap()..])?;
        assert!(doc.descendants().any(|x| x.has_tag_name("permissions")
            && text(x).contains("creativecommons.org/licenses/by/4.0/")));
        let tbl = doc
            .descendants()
            .filter(|x| x.has_tag_name("table-wrap"))
            .nth(table - 1)
            .unwrap();
        let id = tbl.attribute("id").unwrap();
        let rows = tbl.descendants().find(|x| x.has_tag_name("tbody")).unwrap();
        let head: Vec<_> = tbl
            .descendants()
            .filter(|x| x.has_tag_name("th"))
            .map(text)
            .collect();
        let temps: Vec<_> = head
            .iter()
            .filter_map(|s| s.replace(['T', '=', 'K', ' '], "").parse::<f64>().ok())
            .filter(|x| *x > 200.)
            .collect();
        let mut sol = String::new();
        let before = n;
        for (ix, row) in rows.children().filter(|x| x.has_tag_name("tr")).enumerate() {
            let cols: Vec<_> = row
                .children()
                .filter(|x| x.has_tag_name("td"))
                .map(text)
                .collect();
            if cols[0].replace(' ', "") == "xidl" {
                continue;
            }
            if pmcid == "PMC13470819" && cols.len() == 1 {
                sol = cols[0].clone();
                continue;
            }
            let count = match pmcid {
                "PMC13470819" => 1,
                "PMC12980224" => 4,
                _ => {
                    assert_eq!(temps.len(), cols.len() - 1);
                    temps.len()
                }
            };
            for j in 0..count {
                let raw = &cols[j + 1];
                let (a, s1, s2, basis, f, t, scale) = match (pmcid, table) {
                    ("PMC13470819", _) => (solute, sol.as_str(), "", "", "", cols[0].parse()?, 1.),
                    ("PMC12980224", _) => (
                        [
                            "trans-polydatin",
                            "p-coumaric acid",
                            "quercetin",
                            "trans-resveratrol",
                        ][j],
                        cols[0].as_str(),
                        "",
                        "",
                        "",
                        298.2,
                        1e-5,
                    ),
                    ("PMC8196874", 2) => (
                        solute,
                        "propylene glycol",
                        "water",
                        "mass",
                        cols[0].as_str(),
                        temps[j],
                        1.,
                    ),
                    ("PMC7696640", _) => (
                        solute,
                        "ethanol",
                        "water",
                        "mole",
                        cols[0].as_str(),
                        temps[j],
                        1e-3,
                    ),
                    _ => (solute, cols[0].as_str(), "", "", "", temps[j], 1.),
                };
                let x = parse_x(raw, scale);
                let flag = if !f.is_empty() && matches!(f.parse::<f64>()?, 0. | 1.) {
                    endpoint += 1;
                    "endpoint"
                } else if s1 == "PEG-400" {
                    polymer += 1;
                    "polydisperse"
                } else {
                    "unreviewed"
                };
                let page = pp;
                let disposition = if pmcid == "PMC7696640" && t == 293.15 {
                    "method_range_conflict"
                } else if s1 == "H20" {
                    "water_typography"
                } else {
                    flag
                };
                assert!(locators.insert((pmcid, id.to_owned(), ix, j)));
                systems.insert((
                    doi.to_string(),
                    a.to_string(),
                    s1.to_string(),
                    s2.to_string(),
                ));
                *per_article.entry(doi.to_string()).or_default() += 1;
                out.write_record([
                    doi,
                    pmcid,
                    id,
                    page,
                    &(ix + 1).to_string(),
                    &(j + 2).to_string(),
                    a,
                    s1,
                    s2,
                    f,
                    basis,
                    &t.to_string(),
                    &p.to_string(),
                    raw,
                    &scale.to_string(),
                    &format!("{x:.12}"),
                    unc,
                    method,
                    "experimental_reported",
                    &overlap.to_string(),
                    disposition,
                ])?;
                n += 1;
                same_doi += usize::from(overlap);
            }
        }
        assert_eq!(n - before, want, "table {id}");
    }
    out.flush()?;
    let info = json!({"snapshot":"2026-12-20","data":"literature_data.csv","records":n,"by_doi":per_article,"publication_solute_reported_solvent_keys":systems.len(),"binary_endpoint_rows":endpoint,"peg400_rows":polymer,"rows_shared_doi":same_doi,"upstream":"PMC Open Access version 1, JATS XML. See article_manifest.csv and raw.sha256","license":"CC BY 4.0, https://creativecommons.org/licenses/by/4.0/","changes":"Flattened whitespace and superscripts; removed parenthetical SD only for numeric projection; applied declared scale. p in kPa. No imputed identities. Retained labels and printed SD text.","locator":"XML table-wrap id and one-based body tr and td. PDF pages counted from 1.","restriction":"No supplement extraction or automatic benchmark admission. UID uniqueness is not evidence of independence. Dose, safety or production use unsupported."});
    fs::write(
        format!("{DEST}/extraction_provenance.json"),
        serde_json::to_string_pretty(&info)?,
    )?;
    println!("{info:#}");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scaled() {
        assert!((parse_x("2.54", 1e-3) - 0.00254).abs() < 1e-15);
        assert!((parse_x("6.732", 1e-5) - 0.00006732).abs() < 1e-15);
    }
    #[test]
    fn sd() {
        assert_eq!(parse_x("3.90 × 10−4 (0.03)", 1.), 0.00039);
    }
    #[test]
    #[should_panic]
    fn physical() {
        parse_x("1.2", 1.);
    }
}
