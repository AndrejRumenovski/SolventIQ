use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use calamine::{Reader, Xlsx};
use std::io::Cursor;

pub const FIELDS: [&str; 21] = [
    "source_id",
    "solute",
    "solvent_id",
    "solvent",
    "form",
    "batch",
    "method",
    "temperature",
    "temperature_unit",
    "value",
    "unit",
    "qualifier",
    "provenance",
    "replicate",
    "u_x",
    "preparation",
    "analytical",
    "solute_g_mol",
    "solvent_g_mol",
    "equilibrium",
    "kind",
];
pub const LIMIT: usize = 8 * 1024 * 1024;
pub const MAX_ROWS: usize = 20000;

#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct FileData {
    pub name: String,
    pub sha256: String,
    pub bytes64: String,
}
impl FileData {
    pub fn new(name: String, data: &[u8]) -> Result<Self> {
        ensure!(
            !data.is_empty() && data.len() <= LIMIT,
            "Expected a nonempty file up to 8 MiB"
        );
        Ok(Self {
            name,
            sha256: hash(data),
            bytes64: STANDARD.encode(data),
        })
    }
    pub fn bytes(&self) -> Result<Vec<u8>> {
        let data = STANDARD.decode(&self.bytes64)?;
        ensure!(
            data.len() <= LIMIT && hash(&data) == self.sha256,
            "Damaged input file"
        );
        Ok(data)
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub file: Arc<FileData>,
    pub mapping: Vec<Option<usize>>,
}
pub struct Table {
    pub source: Source,
    pub headers: Vec<String>,
    pub data: Vec<Vec<String>>,
}
impl Table {
    pub fn read(file: Arc<FileData>) -> Result<Self> {
        let b = file.bytes()?;
        let (headers, data): (Vec<String>, Vec<Vec<String>>) = match file
            .name
            .rsplit('.')
            .next()
            .unwrap_or("")
            .to_lowercase()
            .as_str()
        {
            "csv" => {
                let mut r = csv::Reader::from_reader(&b[..]);
                let h = r.headers()?.iter().map(String::from).collect();
                let rows = r
                    .records()
                    .take(MAX_ROWS + 1)
                    .map(|x| Ok(x?.iter().map(String::from).collect()))
                    .collect::<Result<Vec<_>>>()?;
                (h, rows)
            }
            "json" => {
                let unique: Vec<UniqueRecord> =
                    serde_json::from_slice(&b).context("Use an array of flat JSON objects")?;
                let v: Vec<_> = unique.into_iter().map(|row| row.0).collect();
                let h: Vec<_> = v
                    .iter()
                    .flat_map(|x| x.keys().cloned())
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
                ensure!(h.len() <= 64 && v.len() <= MAX_ROWS, "Table too large");
                let mut data = Vec::new();
                for obj in v {
                    let mut row = Vec::new();
                    for k in &h {
                        row.push(match obj.get(k) {
                            None | Some(Value::Null) => String::new(),
                            Some(Value::String(s)) => s.clone(),
                            Some(x) if x.is_boolean() || x.is_number() => x.to_string(),
                            _ => bail!("Nested JSON fields unsupported"),
                        })
                    }
                    data.push(row)
                }
                (h, data)
            }
            "xlsx" => {
                let mut zip = zip::ZipArchive::new(Cursor::new(&b))?;
                ensure!(zip.len() <= 512, "Too many workbook parts");
                let mut bytes = 0u64;
                for i in 0..zip.len() {
                    let e = zip.by_index(i)?;
                    bytes = bytes.saturating_add(e.size());
                    ensure!(
                        bytes <= 32 * 1024 * 1024 && !e.name()?.to_lowercase().ends_with(".bin"),
                        "Large or embedded workbook unsupported"
                    )
                }
                let mut book = Xlsx::new(Cursor::new(&b))?;
                let sheets = book.sheet_names();
                ensure!(sheets.len() == 1, "Use one worksheet of values only");
                ensure!(
                    book.worksheet_formula(&sheets[0])?
                        .used_cells()
                        .next()
                        .is_none(),
                    "Export values only. Formulas are unsupported"
                );
                let range = book.worksheet_range(&sheets[0])?;
                ensure!(
                    range.width() <= 64 && range.height() <= MAX_ROWS + 1,
                    "Sheet too large"
                );
                let mut rows = range
                    .rows()
                    .map(|r| r.iter().map(ToString::to_string).collect::<Vec<_>>());
                (rows.next().context("Missing header")?, rows.collect())
            }
            _ => bail!("Choose CSV, JSON or a single-sheet XLSX file"),
        };
        ensure!(
            !headers.is_empty()
                && headers.len() <= 64
                && !data.is_empty()
                && data.len() <= MAX_ROWS,
            "Expected 1-20000 rows and up to 64 columns"
        );
        let names: Vec<_> = headers.iter().map(|s| s.trim().to_lowercase()).collect();
        ensure!(
            names.iter().all(|s| !s.is_empty() && s.len() <= 100)
                && names.iter().collect::<BTreeSet<_>>().len() == names.len(),
            "Use distinct nonempty headers"
        );
        ensure!(
            data.iter().flatten().all(|s| s.len() <= 512),
            "Cell larger than 512 bytes"
        );
        let mapping = FIELDS
            .iter()
            .map(|x| names.iter().position(|s| s == x))
            .collect();
        Ok(Self {
            headers,
            data,
            source: Source { file, mapping },
        })
    }
    pub fn records(&self) -> Result<Vec<Vec<String>>> {
        let map = &self.source.mapping;
        ensure!(
            map.len() == FIELDS.len() && map[..12].iter().all(Option::is_some),
            "Map the twelve required fields"
        );
        for (i, key) in FIELDS.iter().enumerate().skip(12) {
            if let Some(c) = self
                .headers
                .iter()
                .position(|h| h.trim().eq_ignore_ascii_case(key))
            {
                ensure!(
                    map[i] == Some(c),
                    "Retain recognized metadata columns, including origin and evidence"
                );
            }
        }
        let used = map.iter().flatten().collect::<BTreeSet<_>>();
        ensure!(
            used.len() == map.iter().flatten().count()
                && used.iter().all(|&&i| i < self.headers.len()),
            "Choose a different source column for each field"
        );
        Ok(self
            .data
            .iter()
            .map(|r| {
                map.iter()
                    .map(|i| i.map(|n| r[n].clone()).unwrap_or_default())
                    .collect()
            })
            .collect())
    }
}

// Ordinary JSON maps would silently keep just the last occurrence.
struct UniqueRecord(BTreeMap<String, Value>);
impl<'de> Deserialize<'de> for UniqueRecord {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        struct ReadRecord;
        impl<'de> serde::de::Visitor<'de> for ReadRecord {
            type Value = UniqueRecord;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("unique flat field names")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut m: A,
            ) -> std::result::Result<Self::Value, A::Error> {
                let mut t = BTreeMap::new();
                while let Some((k, v)) = m.next_entry()? {
                    if t.insert(k, v).is_some() {
                        return Err(serde::de::Error::custom("duplicate JSON field"));
                    }
                }
                Ok(UniqueRecord(t))
            }
        }
        d.deserialize_map(ReadRecord)
    }
}
