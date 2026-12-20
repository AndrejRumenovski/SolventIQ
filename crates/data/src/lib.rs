//! Stream BigSolDB 2.2 and MixtureSolDB to verified immutable chunks.
pub mod archives;
pub mod thermoml;
use anyhow::{bail, ensure, Context, Result};
use arrow_array::{ArrayRef, BooleanArray, Float64Array, RecordBatch, StringArray, UInt64Array};
use arrow_schema::{Field, Schema};
use parquet::{arrow::ArrowWriter, basic::Compression, file::properties::WriterProperties};
use serde::{Deserialize, Serialize};
use solventiq_provenance::{json_atomic, row_digest, Fingerprint};
use solventiq_schema::{normalize, Basis, Measurement, Mixture};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
    sync::Arc,
};

pub const VERSION: &str = "v1";
pub const CHUNK_SIZE: usize = 16384;

struct Columns {
    index: HashMap<String, usize>,
    binary: bool,
}
impl Columns {
    fn new(h: &csv::StringRecord) -> Result<Self> {
        let index: HashMap<_, _> = h
            .iter()
            .enumerate()
            .map(|(i, x)| (x.to_owned(), i))
            .collect();
        ensure!(index.len() == h.len(), "duplicate headings");
        ensure!(
            !["gamma", "ln_gamma", "Solubility_ideal(mole_fraction)"]
                .iter()
                .any(|s| index.contains_key(*s)),
            "derived activity file cannot supply independent measurements"
        );
        let binary = index.contains_key("SMILES_Solvent1");
        ensure!(
            binary != index.contains_key("SMILES_Solvent"),
            "unknown or ambiguous schema"
        );
        let extra: &[&str] = if binary {
            &[
                "SMILES_Solvent2",
                "Fraction_Solvent1",
                "Fraction_Solvent2",
                "Fraction_Type",
                "IsPureSolventEndpoint",
            ]
        } else {
            &["solid_form_label"]
        };
        for name in [
            "SMILES_Solute",
            "Temperature_K",
            "Solubility(mole_fraction)",
            "Source",
        ]
        .iter()
        .chain(extra)
        {
            ensure!(index.contains_key(*name), "missing field {name}");
        }
        Ok(Self { index, binary })
    }
    fn parse(&self, r: &csv::ByteRecord) -> Result<Measurement> {
        ensure!(r.len() == self.index.len(), "field count mismatch");
        let get =
            |key: &str| std::str::from_utf8(&r[self.index[key]]).with_context(|| key.to_owned());
        let number = |key: &str| {
            get(key)?
                .parse::<f64>()
                .with_context(|| format!("invalid number {key}"))
        };
        let (a, mixture, form_label) = if self.binary {
            let m = Mixture {
                solvent_b: get("SMILES_Solvent2")?.into(),
                basis: match get("Fraction_Type")? {
                    "mass" => Basis::Mass,
                    "mole" => Basis::Mole,
                    _ => bail!("invalid basis"),
                },
                fraction_a: number("Fraction_Solvent1")?,
                fraction_b: number("Fraction_Solvent2")?,
                endpoint: get("IsPureSolventEndpoint")?
                    .to_ascii_lowercase()
                    .parse()
                    .context("endpoint flag")?,
            };
            (get("SMILES_Solvent1")?, Some(m), None)
        } else {
            let label = get("solid_form_label")?;
            (
                get("SMILES_Solvent")?,
                None,
                (!label.is_empty()).then(|| label.into()),
            )
        };
        let m = Measurement {
            solute: get("SMILES_Solute")?.into(),
            solvent_a: a.into(),
            mixture,
            temperature_k: normalize(number("Temperature_K")?, "K")?.0,
            x: normalize(number("Solubility(mole_fraction)")?, "mole_fraction")?.0,
            doi: get("Source")?.into(),
            form_label,
        };
        m.validate()?;
        Ok(m)
    }
}

struct DataRow {
    ordinal: u64,
    value: Measurement,
    duplicate: bool,
}
fn parquet(path: &Path, input: &Fingerprint, rows: &[DataRow]) -> Result<()> {
    let vals = || rows.iter().map(|r| &r.value);
    let mixes = || vals().map(|v| v.mixture.as_ref());
    let cols: Vec<(&str, bool, ArrayRef)> = vec![
        (
            "source_sha256",
            false,
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|_| input.sha256.as_str()),
            )),
        ),
        (
            "record",
            false,
            Arc::new(UInt64Array::from_iter_values(
                rows.iter().map(|r| r.ordinal),
            )),
        ),
        (
            "doi",
            false,
            Arc::new(StringArray::from_iter_values(
                vals().map(|v| v.doi.as_str()),
            )),
        ),
        (
            "solute_smiles",
            false,
            Arc::new(StringArray::from_iter_values(
                vals().map(|v| v.solute.as_str()),
            )),
        ),
        (
            "solid_form_label",
            true,
            Arc::new(StringArray::from_iter(
                vals().map(|v| v.form_label.as_deref()),
            )),
        ),
        (
            "temperature_k",
            false,
            Arc::new(Float64Array::from_iter_values(
                vals().map(|v| v.temperature_k),
            )),
        ),
        (
            "x_solute",
            false,
            Arc::new(Float64Array::from_iter_values(vals().map(|v| v.x))),
        ),
        (
            "solvent_a_smiles",
            false,
            Arc::new(StringArray::from_iter_values(
                vals().map(|v| v.solvent_a.as_str()),
            )),
        ),
        (
            "solvent_b_smiles",
            true,
            Arc::new(StringArray::from_iter(
                mixes().map(|v| v.map(|m| m.solvent_b.as_str())),
            )),
        ),
        (
            "fraction_basis",
            true,
            Arc::new(StringArray::from_iter(mixes().map(|v| {
                v.map(|m| match m.basis {
                    Basis::Mass => "mass",
                    Basis::Mole => "mole",
                })
            }))),
        ),
        (
            "fraction_a",
            true,
            Arc::new(Float64Array::from_iter(
                mixes().map(|v| v.map(|m| m.fraction_a)),
            )),
        ),
        (
            "fraction_b",
            true,
            Arc::new(Float64Array::from_iter(
                mixes().map(|v| v.map(|m| m.fraction_b)),
            )),
        ),
        (
            "pure_endpoint",
            true,
            Arc::new(BooleanArray::from_iter(
                mixes().map(|v| v.map(|m| m.endpoint)),
            )),
        ),
        (
            "duplicate",
            false,
            Arc::new(BooleanArray::from_iter(
                rows.iter().map(|r| Some(r.duplicate)),
            )),
        ),
    ];
    let schema = Arc::new(Schema::new(
        cols.iter()
            .map(|(name, nullable, col)| Field::new(*name, col.data_type().clone(), *nullable))
            .collect::<Vec<_>>(),
    ));
    let batch = RecordBatch::try_new(schema.clone(), cols.into_iter().map(|c| c.2).collect())?;
    let props = WriterProperties::builder()
        .set_compression(Compression::SNAPPY)
        .build();
    let mut writer = ArrowWriter::try_new(File::create(path)?, schema, Some(props))?;
    writer.write(&batch)?;
    writer.close()?;
    Ok(())
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Chunk {
    pub first: u64,
    pub count: usize,
    pub accepted: usize,
    pub rejected: usize,
    pub duplicates: usize,
    pub endpoints: usize,
    pub parquet: Fingerprint,
    pub quarantine: Fingerprint,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Run {
    pub version: String,
    pub source: String,
    pub input: Fingerprint,
    pub binary: bool,
    pub accepted: usize,
    pub rejected: usize,
    pub duplicates: usize,
    pub endpoints: usize,
    pub parts: Vec<Chunk>,
}
/// Replays the record stream for duplicate state and rebuilds only missing or damaged chunks.
pub fn ingest(source: &Path, out: &Path, bad: &Path, chunk_size: usize) -> Result<(Run, usize)> {
    ensure!(chunk_size > 0, "chunk size must be positive");
    let input = Fingerprint::file(source)?;
    let mut csv = csv::ReaderBuilder::new().flexible(true).from_path(source)?;
    let h = Columns::new(csv.headers()?)?;
    let key = format!("{}-{}-{}", VERSION, chunk_size, input.sha256);
    let out = out.join(&key);
    let bad = bad.join(&key);
    fs::create_dir_all(&out)?;
    fs::create_dir_all(&bad)?;
    ensure!(
        out.canonicalize()? != bad.canonicalize()?,
        "output and quarantine must be separate"
    );
    let mut run = Run {
        version: VERSION.into(),
        source: source.display().to_string(),
        input,
        binary: h.binary,
        accepted: 0,
        rejected: 0,
        duplicates: 0,
        endpoints: 0,
        parts: vec![],
    };
    let mut records = csv.into_byte_records();
    let mut seen = HashSet::new();
    let mut reused = 0;
    loop {
        let first = (run.accepted + run.rejected + 1) as u64;
        let batch = records
            .by_ref()
            .take(chunk_size)
            .collect::<csv::Result<Vec<_>>>()?;
        if batch.is_empty() {
            break;
        }
        let flags: Vec<_> = batch
            .iter()
            .map(|r| !seen.insert(row_digest(r.iter())))
            .collect();
        let pname = out.join(format!("{first:010}.parquet"));
        let qname = bad.join(format!("{first:010}.jsonl"));
        let mark = pname.with_extension("json");
        let dups = flags.iter().filter(|&&v| v).count();
        let prior = File::open(&mark)
            .ok()
            .and_then(|f| serde_json::from_reader::<_, Chunk>(f).ok())
            .filter(|c| {
                c.first == first
                    && c.count == batch.len()
                    && c.accepted.checked_add(c.rejected) == Some(c.count)
                    && c.duplicates == dups
                    && c.endpoints <= c.accepted
                    && c.parquet.verify(&pname).is_ok()
                    && c.quarantine.verify(&qname).is_ok()
            });
        let part = if let Some(c) = prior {
            reused += 1;
            c
        } else {
            let tmp = format!("{}.partial", std::process::id());
            let mut quarantine = BufWriter::new(File::create(qname.with_extension(&tmp))?);
            let mut rows = Vec::new();
            let mut endpoints = 0;
            for (offset, (r, duplicate)) in batch.iter().zip(flags).enumerate() {
                let ordinal = first + offset as u64;
                match h.parse(r) {
                    Ok(value) => {
                        if value.mixture.as_ref().is_some_and(|m| m.endpoint) {
                            endpoints += 1;
                        }
                        rows.push(DataRow {
                            ordinal,
                            value,
                            duplicate,
                        });
                    }
                    Err(err) => {
                        serde_json::to_writer(
                            &mut quarantine,
                            &serde_json::json!({
                                "source_sha256":run.input.sha256,"record":ordinal,"byte_offset":r.position().map(|p|p.byte()),
                                "reason":format!("{err:#}"),"duplicate":duplicate
                            }),
                        )?;
                        writeln!(quarantine)?;
                    }
                }
            }
            quarantine.flush()?;
            drop(quarantine);
            parquet(&pname.with_extension(&tmp), &run.input, &rows)?;
            fs::rename(qname.with_extension(&tmp), &qname)?;
            fs::rename(pname.with_extension(&tmp), &pname)?;
            let c = Chunk {
                first,
                count: batch.len(),
                accepted: rows.len(),
                rejected: batch.len() - rows.len(),
                duplicates: dups,
                endpoints,
                parquet: Fingerprint::file(&pname)?,
                quarantine: Fingerprint::file(&qname)?,
            };
            json_atomic(&mark, &c)?;
            c
        };
        run.accepted += part.accepted;
        run.rejected += part.rejected;
        run.duplicates += part.duplicates;
        run.endpoints += part.endpoints;
        run.parts.push(part);
    }
    ensure!(!run.parts.is_empty(), "data file has no records");
    run.input.verify(source)?;
    json_atomic(&out.join("manifest.json"), &run)?;
    Ok((run, reused))
}
