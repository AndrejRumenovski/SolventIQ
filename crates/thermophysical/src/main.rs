//! Recompute the NIST archive census. One article in memory at a time. No network.
use anyhow::{bail, ensure, Context, Result};
use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use quick_xml::{events::Event, Reader};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as V};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fs::{self, File},
    io::{self, BufReader, BufWriter, Read, Write},
};

const OUT: &str = "research/thermophysical";
const INPUT: &str = "data/raw/nist/ThermoML.v2020-09-30.tgz";
const SHA: &str = "231161b5e443dc1ae0e5da8429d86a88474cb722016e5b790817bb31c58d7ec2";

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
struct Counts {
    blocks: usize,
    rows: usize,
    property_values: usize,
}

fn xml_counts(bytes: &[u8]) -> Result<Counts> {
    let mut reader = Reader::from_reader(bytes);
    let mut counts = Counts::default();
    let mut inside = false;
    loop {
        match reader.read_event()? {
            Event::Start(e) | Event::Empty(e) => match e.local_name().as_ref() {
                b"PureOrMixtureData" => {
                    inside = true;
                    counts.blocks += 1;
                }
                b"NumValues" if inside => counts.rows += 1,
                b"PropertyValue" if inside => counts.property_values += 1,
                _ => {}
            },
            Event::End(e) if e.local_name().as_ref() == b"PureOrMixtureData" => inside = false,
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(counts)
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct Article {
    Citation: V,
    #[serde(default)]
    Compound: Vec<V>,
    #[serde(default)]
    PureOrMixtureData: Vec<Block>,
    #[serde(default)]
    ReactionData: Vec<V>,
}
#[derive(Deserialize)]
#[allow(non_snake_case)]
struct Block {
    NumValues: Vec<Row>,
    Property: Vec<V>,
    Component: Vec<V>,
    PhaseID: Vec<V>,
    #[serde(default)]
    Variable: Vec<V>,
    #[serde(default)]
    Constraint: Vec<V>,
    nPureOrMixtureDataNumber: u64,
}
#[derive(Deserialize)]
#[allow(non_snake_case)]
struct Row {
    #[serde(default)]
    VariableValue: Vec<Variable>,
    PropertyValue: Vec<Measurement>,
}
#[derive(Deserialize)]
#[allow(non_snake_case)]
struct Variable {
    nVarNumber: u64,
    nVarValue: f64,
}
#[derive(Deserialize)]
#[allow(non_snake_case)]
struct Measurement {
    nPropNumber: u64,
    nPropValue: Option<f64>,
    CombinedUncertainty: Option<serde::de::IgnoredAny>,
    PropUncertainty: Option<serde::de::IgnoredAny>,
}

#[derive(Default, Serialize)]
struct Totals {
    articles_json: usize,
    articles_xml: usize,
    distinct_citation_dois: usize,
    missing_doi_fallback: usize,
    article_ids_with_fallback: usize,
    doi_path_discrepancies: usize,
    compound_occurrences: usize,
    distinct_standard_inchikeys: usize,
    unkeyed_occurrences: usize,
    distinct_resolved_component_sets: usize,
    distinct_resolved_publication_component_sets: usize,
    unresolved_blocks: usize,
    rows_unresolved_system: usize,
    property_definitions: usize,
    uncertain_values: usize,
    non_numeric_values: usize,
    pure_or_mixture_json: Counts,
    pure_or_mixture_xml: Counts,
    excluded_reaction_blocks: usize,
    excluded_reaction_rows: usize,
    blocks_by_component_count: Map<usize, usize>,
    rows_by_component_count: Map<usize, usize>,
    rows_by_phase_candidate: Map<String, usize>,
    candidate_sle_mole_fraction_values: usize,
    candidate_sle_mole_fraction_systems: usize,
    paired_xml_agreement: usize,
}

#[derive(Default)]
struct Summary {
    definitions: usize,
    values: usize,
    numeric: usize,
    uncertainty: usize,
    pure: usize,
    binary: usize,
    higher: usize,
    sle: usize,
    vle: usize,
    lle: usize,
    known_temperature: usize,
    known_pressure: usize,
    methods: Map<String, usize>,
    papers: Set<usize>,
    systems: Set<usize>,
}

fn phase_candidate(phases: &[V]) -> &'static str {
    let mut liquid = 0;
    let mut gas = false;
    let mut crystal = false;
    for p in phases {
        match p["ePhase"].as_str().unwrap_or("") {
            "Gas" | "Ideal gas" => gas = true,
            "Liquid" => liquid += 1,
            s if s.starts_with("Liquid mixture ") || s.starts_with("Solution") => liquid += 1,
            s if s.starts_with("Crystal") || s == "Metastable crystal" => crystal = true,
            _ => {}
        }
    }
    match (liquid, gas, crystal) {
        (1, false, true) => "SLE",
        (1, true, false) => "VLE",
        (2.., false, false) => "LLE",
        (1.., _, true) | (2.., true, _) => "complex",
        _ => "other",
    }
}

fn field<'a>(value: &'a V, key: &str) -> Option<&'a str> {
    value.as_object()?.values().find_map(|g| g[key].as_str())
}
fn metadata(prop: &V) -> Result<(&str, &str, &str)> {
    let group = &prop["Property-MethodID"]["PropertyGroup"];
    let (family, method) = group
        .as_object()
        .context("malformed property group")?
        .iter()
        .find(|(_, m)| m["ePropName"].is_string())
        .context("missing property")?;
    Ok((
        family,
        method["ePropName"].as_str().unwrap(),
        field(group, "eMethodName")
            .or_else(|| field(group, "sMethodName"))
            .unwrap_or("unspecified"),
    ))
}

#[derive(Default)]
struct Catalog {
    totals: Totals,
    inchikeys: Set<String>,
    systems: Map<Vec<String>, usize>,
    papers: Map<String, usize>,
    paper_systems: Set<(usize, usize)>,
    sle_systems: Set<usize>,
    properties: Map<(String, String), Summary>,
}
fn key_for<T: Ord>(map: &mut Map<T, usize>, key: T) -> usize {
    let id = map.len();
    *map.entry(key).or_insert(id)
}

impl Catalog {
    fn add(&mut self, path: &str, a: Article, index: &mut impl Write) -> Result<Counts> {
        let t = &mut self.totals;
        t.articles_json += 1;
        let doi = a.Citation["sDOI"].as_str().unwrap_or_else(|| {
            t.missing_doi_fallback += 1;
            path
        });
        if !doi.eq_ignore_ascii_case(path) {
            t.doi_path_discrepancies += 1;
        }
        let article = key_for(&mut self.papers, doi.to_lowercase());
        let mut compounds = Map::new();
        for c in &a.Compound {
            t.compound_occurrences += 1;
            if let Some(key) = c["sStandardInChIKey"].as_str().filter(|k| !k.is_empty()) {
                self.inchikeys.insert(key.into());
                compounds.insert(c["RegNum"]["nOrgNum"].as_u64().context("nOrgNum")?, key);
            } else {
                t.unkeyed_occurrences += 1;
            }
        }
        t.excluded_reaction_blocks += a.ReactionData.len();
        for rxn in a.ReactionData {
            t.excluded_reaction_rows += rxn["NumValues"].as_array().map_or(0, Vec::len);
        }
        let mut counts = Counts::default();
        for b in a.PureOrMixtureData {
            counts.blocks += 1;
            let n = b.NumValues.len();
            counts.rows += n;
            let nc = b.Component.len();
            *t.blocks_by_component_count.entry(nc).or_default() += 1;
            *t.rows_by_component_count.entry(nc).or_default() += n;
            let keys = b
                .Component
                .iter()
                .map(|c| {
                    compounds
                        .get(&c["RegNum"]["nOrgNum"].as_u64()?)
                        .map(|s| s.to_string())
                })
                .collect::<Option<Vec<_>>>();
            let sys = if let Some(mut sorted) = keys.clone() {
                sorted.sort();
                let id = key_for(&mut self.systems, sorted);
                self.paper_systems.insert((article, id));
                Some(id)
            } else {
                t.unresolved_blocks += 1;
                t.rows_unresolved_system += n;
                None
            };
            let phase = phase_candidate(&b.PhaseID);
            *t.rows_by_phase_candidate.entry(phase.into()).or_default() += n;
            let mut values: Map<u64, [usize; 3]> = Map::new();
            let mut inside_unit_interval: Map<u64, usize> = Map::new();
            let mut ranges: Map<u64, [f64; 2]> = Map::new();
            for row in b.NumValues {
                for val in row.PropertyValue {
                    counts.property_values += 1;
                    let entry = values.entry(val.nPropNumber).or_default();
                    entry[0] += 1;
                    if val.nPropValue.is_some_and(|x| x > 0.0 && x < 1.0) {
                        *inside_unit_interval.entry(val.nPropNumber).or_default() += 1;
                    }
                    if val.nPropValue.is_some_and(f64::is_finite) {
                        entry[1] += 1
                    } else {
                        t.non_numeric_values += 1;
                    }
                    if val.CombinedUncertainty.is_some() || val.PropUncertainty.is_some() {
                        entry[2] += 1;
                        t.uncertain_values += 1;
                    }
                }
                for var in row.VariableValue {
                    let x = var.nVarValue;
                    let range = ranges.entry(var.nVarNumber).or_insert([x, x]);
                    range[0] = range[0].min(x);
                    range[1] = range[1].max(x);
                }
            }
            let condition = |field: &str| {
                b.Variable
                    .iter()
                    .any(|v| !v["VariableID"]["VariableType"][field].is_null())
                    || b.Constraint
                        .iter()
                        .any(|c| !c["ConstraintID"]["ConstraintType"][field].is_null())
            };
            writeln!(
                index,
                "{}",
                json!({"member":path,"doi":doi,"block":b.nPureOrMixtureDataNumber,
          "components":b.Component,"standard_inchikeys":keys,"phases":b.PhaseID,"candidate":phase,
          "constraints":b.Constraint,"variables":b.Variable,"variable_ranges":ranges,"properties":b.Property,
          "rows":n,"counts_by_property":values,"inside_unit_interval":inside_unit_interval})
            )?;
            for p in &b.Property {
                let id = p["nPropNumber"].as_u64().context("nPropNumber")?;
                let (family, property, method) = metadata(p)?;
                let [count, numeric, uncert] = values.remove(&id).unwrap_or_default();
                let s = self
                    .properties
                    .entry((family.into(), property.into()))
                    .or_default();
                t.property_definitions += 1;
                s.definitions += 1;
                s.values += count;
                s.numeric += numeric;
                s.uncertainty += uncert;
                s.papers.insert(article);
                if let Some(sys) = sys {
                    s.systems.insert(sys);
                }
                *s.methods.entry(method.into()).or_default() += count;
                if condition("eTemperature") {
                    s.known_temperature += count;
                }
                if condition("ePressure") {
                    s.known_pressure += count;
                }
                match nc {
                    1 => s.pure += count,
                    2 => s.binary += count,
                    _ => s.higher += count,
                };
                match phase {
                    "SLE" => s.sle += count,
                    "VLE" => s.vle += count,
                    "LLE" => s.lle += count,
                    _ => {}
                };
                if phase == "SLE" && nc >= 2 && property == "Mole fraction" {
                    t.candidate_sle_mole_fraction_values += count;
                    if let Some(sys) = sys {
                        self.sle_systems.insert(sys);
                    }
                }
            }
            ensure!(values.is_empty(), "undeclared property number");
        }
        Ok(counts)
    }

    fn output(mut self) -> Result<()> {
        let mut doi_file = BufWriter::new(File::create("data/processed/thermophysical/doi.txt")?);
        for doi in self.papers.keys() {
            writeln!(doi_file, "{doi}")?;
        }
        doi_file.flush()?;
        let t = &mut self.totals;
        t.article_ids_with_fallback = self.papers.len();
        t.distinct_citation_dois = self.papers.len() - t.missing_doi_fallback;
        t.distinct_standard_inchikeys = self.inchikeys.len();
        t.distinct_resolved_component_sets = self.systems.len();
        t.distinct_resolved_publication_component_sets = self.paper_systems.len();
        t.candidate_sle_mole_fraction_systems = self.sle_systems.len();
        let mut inventory = csv::Writer::from_path(format!("{OUT}/property_inventory.csv"))?;
        let mut methods = csv::Writer::from_path(format!("{OUT}/measurement_methods.csv"))?;
        inventory.write_record([
            "family",
            "property_with_native_unit",
            "definitions",
            "values",
            "numeric",
            "uncertainty_object",
            "articles",
            "resolved_systems",
            "methods",
            "pure",
            "binary",
            "higher",
            "sle_candidate",
            "vle_candidate",
            "lle_candidate",
            "temperature_context",
            "pressure_context",
            "commercial_gate",
        ])?;
        methods.write_record(["family", "property_with_native_unit", "method", "values"])?;
        for ((family, name), s) in self.properties {
            inventory.serialize((
                &family,
                &name,
                (
                    s.definitions,
                    s.values,
                    s.numeric,
                    s.uncertainty,
                    s.papers.len(),
                    s.systems.len(),
                    s.methods.len(),
                    s.pure,
                    s.binary,
                    s.higher,
                    s.sle,
                    s.vle,
                    s.lle,
                    s.known_temperature,
                    s.known_pressure,
                ),
                "NIST-review",
            ))?;
            for (method, count) in s.methods {
                methods.serialize((&family, &name, method, count))?;
            }
        }
        inventory.flush()?;
        methods.flush()?;
        let results = serde_json::to_string_pretty(t)?;
        println!("{results}");
        fs::write(format!("{OUT}/census.json"), format!("{results}\n"))?;
        Ok(())
    }
}

fn main() -> Result<()> {
    let mut sha = Sha256::new();
    io::copy(&mut File::open(INPUT)?, &mut sha)?;
    ensure!(format!("{:x}", sha.finalize()) == SHA, "wrong archive");
    let mut archive = tar::Archive::new(GzDecoder::new(BufReader::new(File::open(INPUT)?)));
    let mut catalog = Catalog::default();
    let mut json = Map::new();
    let mut xml = Map::new();
    let mut bytes = vec![];
    fs::create_dir_all("data/processed/thermophysical")?;
    let mut index = GzEncoder::new(
        BufWriter::new(File::create(
            "data/processed/thermophysical/blocks.jsonl.gz",
        )?),
        Compression::fast(),
    );
    for file in archive.entries()? {
        let mut file = file?;
        if !file.header().entry_type().is_file() {
            continue;
        }
        let path = file.path()?.to_string_lossy().to_string();
        bytes.clear();
        file.read_to_end(&mut bytes)?;
        if let Some(stem) = path.strip_suffix(".json") {
            let article = serde_json::from_slice(&bytes).with_context(|| path.clone())?;
            let counts = catalog
                .add(stem, article, &mut index)
                .with_context(|| path.clone())?;
            ensure!(
                json.insert(stem.to_string(), counts).is_none(),
                "duplicate JSON {path}"
            );
        } else if let Some(stem) = path.strip_suffix(".xml") {
            ensure!(
                xml.insert(stem.to_string(), xml_counts(&bytes)?).is_none(),
                "duplicate XML {path}"
            );
        } else {
            bail!("unknown file {path}");
        }
    }
    index.finish()?.flush()?;
    let t = &mut catalog.totals;
    t.articles_xml = xml.len();
    ensure!(json.len() == xml.len(), "unpaired files");
    for (stem, j) in json {
        let x = xml.remove(&stem).context("missing XML")?;
        ensure!(j == x, "count disagreement: {stem} JSON {j:?} XML {x:?}");
        t.paired_xml_agreement += 1;
        for (total, delta) in [
            (&mut t.pure_or_mixture_json, j),
            (&mut t.pure_or_mixture_xml, x),
        ] {
            total.blocks += delta.blocks;
            total.rows += delta.rows;
            total.property_values += delta.property_values;
        }
    }
    catalog.output()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reaction_exclusion_and_multiresponse() {
        let c=xml_counts(b"<Root><ReactionData><NumValues/></ReactionData><PureOrMixtureData><NumValues><PropertyValue/><PropertyValue/></NumValues></PureOrMixtureData></Root>").unwrap();
        assert_eq!(
            c,
            Counts {
                blocks: 1,
                rows: 1,
                property_values: 2
            }
        );
    }
    #[test]
    fn phase_heuristic() {
        let phase = |s: &str| json!({"ePhase":s});
        assert_eq!(
            phase_candidate(&[phase("Crystal 1"), phase("Liquid")]),
            "SLE"
        );
        assert_eq!(
            phase_candidate(&[phase("Liquid crystal of unknown type"), phase("Gas")]),
            "other"
        );
        assert_eq!(
            phase_candidate(&[phase("Liquid mixture 1"), phase("Liquid mixture 2")]),
            "LLE"
        );
        assert_eq!(
            phase_candidate(&[phase("Liquid"), phase("Gas"), phase("Crystal")]),
            "complex"
        );
    }
}
