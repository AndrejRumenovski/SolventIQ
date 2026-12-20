use anyhow::{ensure, Result};
use std::collections::BTreeSet as Set;
use std::fs;
fn text(n: roxmltree::Node) -> String {
    n.descendants()
        .filter(|d| d.is_text())
        .filter_map(|d| d.text())
        .collect::<Vec<_>>()
        .join("")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn main() -> Result<()> {
    let mut primary = Set::new();
    let mut doilist = Set::new();
    let mut refkeys = Set::new();
    for r in csv::Reader::from_path("research/identity/independent_reference.csv")?.records() {
        refkeys.insert(r?[3].to_string());
    }
    for (path, j) in [(solventiq_core::PURE, 12), (solventiq_core::MIX, 17)] {
        for r in csv::Reader::from_path(path)?.records() {
            let r = r?;
            doilist.insert(r[j].trim().to_ascii_lowercase());
            primary.insert(r[0].to_string());
        }
    }
    let root = "data/raw/phase_2";
    let mut index = csv::Writer::from_path("research/phase_2/article_index.csv")?;
    let mut tables = csv::Writer::from_path("data/processed/phase_2/tables.csv")?;
    index.write_record(["pmcid", "doi", "title", "tables", "known_doi", "licence"])?;
    tables.write_record(["pmcid", "table", "row", "text"])?;
    for id in [
        "PMC12156870",
        "PMC12430001",
        "PMC12655719",
        "PMC13147324",
        "PMC13219517",
        "PMC13691287",
        "PMC13801867",
    ] {
        let s = fs::read_to_string(format!("{root}/{id}.xml"))?;
        let xml = roxmltree::Document::parse_with_options(
            &s,
            roxmltree::ParsingOptions {
                allow_dtd: true,
                ..Default::default()
            },
        )?;
        let doi = text(
            xml.descendants()
                .find(|n| n.has_tag_name("article-id") && n.attribute("pub-id-type") == Some("doi"))
                .unwrap(),
        )
        .to_lowercase();
        let title = text(
            xml.descendants()
                .find(|n| n.has_tag_name("article-title"))
                .unwrap(),
        );
        ensure!(s.contains("creativecommons.org/licenses/by/4.0"));
        let mut count = 0;
        for (i, t) in xml
            .descendants()
            .filter(|n| n.has_tag_name("table-wrap"))
            .enumerate()
        {
            count += 1;
            for (j, r) in t
                .descendants()
                .filter(|n| n.has_tag_name("tr") || n.has_tag_name("caption"))
                .enumerate()
            {
                let cells = r
                    .children()
                    .filter(|c| c.is_element())
                    .map(text)
                    .collect::<Vec<_>>()
                    .join("|");
                tables.serialize((id, i + 1, j, cells))?;
            }
        }
        index.serialize((
            id,
            &doi,
            title,
            count,
            doilist.contains(&doi),
            "CC BY 4.0 article",
        ))?;
    }
    let mut keys = Set::new();
    let mut n = 0;
    let mut matchn = Set::new();
    for r in csv::Reader::from_path(format!("{root}/20672192/sigma_profile_index.csv"))?.records() {
        let r = r?;
        n += 1;
        if !r[10].is_empty() {
            keys.insert(r[10].to_string());
            if refkeys.contains(&r[10]) {
                matchn.insert(r[10].to_string());
            }
        }
    }
    let mut des = Set::new();
    let mut nd = 0;
    let mut dup = Set::new();
    let mut repeat = 0;
    for r in csv::Reader::from_path(format!("{root}/10804252/DES_dataset.csv"))?.records() {
        let r = r?;
        nd += 1;
        let mut pair = [r[0].to_string(), r[2].to_string()];
        pair.sort();
        des.insert(pair);
        if !dup.insert(r.as_slice().to_string()) {
            repeat += 1;
        }
    }
    let result = serde_json::json!({"primary_solutes":primary.len(),"sigma_profiles":n,"sigma_distinct_keys":keys.len(),"primary_structure_overlap":matchn.len(),"des_rows":nd,"des_unordered_pairs":des.len(),"des_repeat_rows":repeat});
    fs::write(
        "research/phase_2/new_inventory.json",
        serde_json::to_string_pretty(&result)?,
    )?;
    println!("{result}");
    Ok(())
}
