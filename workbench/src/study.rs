//! Optional calculations. Isolated from selection, balances and the point frontier.
use super::*;
use solventiq_thermodynamics::{DeltaCpJPerMolK, Fusion, JoulePerMol, Kelvin};
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Study {
    pub a: String,
    pub b: String,
    pub basis: String,
    pub source: String,
    pub values: String,
    pub melting: String,
    pub heat: String,
    pub cp: String,
    pub thermal_record: String,
    pub confirmation: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Point {
    pub z: f64,
    pub x: f64,
    pub bounds: Option<[f64; 2]>,
    pub class: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResultSet {
    pub profile: String,
    pub knots: Vec<Point>,
    pub grid: Vec<Point>,
    pub ideal: Option<[f64; 2]>,
}
fn valid(s: &str) -> bool {
    !s.trim().is_empty()
        && !s.chars().any(char::is_control)
        && !matches!(
            s.trim().to_lowercase().as_str(),
            "-" | "unknown" | "none" | "n/a"
        )
}
fn physical(x: f64) -> bool {
    x > 0. && x < 1.
}
impl Study {
    pub fn empty(&self) -> bool {
        self == &Self::default()
    }
    pub fn demo() -> Self {
        Self{a:"A".into(),b:"B".into(),basis:"mole".into(),source:"Simulated binary series SIM01".into(),values:"0,0.040,0.037,0.043\n0.25,0.057,0.053,0.061\n0.50,0.066,0.061,0.071\n0.75,0.061,0.057,0.065\n1,0.050,0.047,0.053".into(),melting:"443".into(),heat:"26000".into(),cp:"0".into(),thermal_record:"Synthetic constant heat illustration".into(),confirmation:None}
    }
    pub fn context(&self, p: &Project) -> String {
        let mut input = self.clone();
        input.confirmation = None;
        hash(
            &serde_json::to_vec(&(
                input,
                &p.config,
                &p.campaign,
                p.synthetic,
                p.sources
                    .iter()
                    .map(|s| (&s.file.sha256, &s.mapping))
                    .collect::<Vec<_>>(),
            ))
            .unwrap(),
        )
    }
    pub fn calculate(&self, p: &Project, cases: &[Case]) -> Result<Option<ResultSet>> {
        if self.empty() {
            return Ok(None);
        }
        ensure!(self.confirmation.as_ref()==Some(&self.context(p)),"INSUFFICIENT EVIDENCE. Confirm the current physical assumptions in Mixture and fusion.");
        let mut knots = vec![];
        let mut grid = vec![];
        let mut ideal = None;
        let hot = num(&p.config["hot_k"])?;
        if [&self.thermal_record, &self.melting, &self.heat, &self.cp]
            .iter()
            .any(|s| !s.is_empty())
        {
            ensure!(valid(&self.thermal_record), "Missing thermal provenance");
            let fusion = Fusion {
                melting: Kelvin::new(self.melting.trim().parse()?)?,
                heat: JoulePerMol::new(self.heat.trim().parse()?)?,
                delta_cp: DeltaCpJPerMolK::new(self.cp.trim().parse()?)?,
            };
            ensure!(
                hot < fusion.melting.value(),
                "OUTSIDE SUPPORTED DOMAIN. Hot endpoint must be below melting."
            );
            let cold = num(&p.config["cold_k"])?;
            let reference = |t| -> Result<f64> {
                let x = fusion.ideal_x(Kelvin::new(t)?)?.value();
                ensure!(physical(x), "Invalid ideal reference");
                Ok(x)
            };
            ideal = Some([reference(cold)?, reference(hot)?]);
        }
        if [&self.a, &self.b, &self.basis, &self.source, &self.values]
            .iter()
            .any(|s| !s.is_empty())
        {
            ensure!(
                valid(&self.source)
                    && self.a != self.b
                    && matches!(self.basis.as_str(), "mass" | "mole"),
                "Use two distinct candidate IDs, a basis, and a source record"
            );
            let measured = |id: &str| -> Result<f64> {
                let c = cases
                    .iter()
                    .find(|c| c.id == id)
                    .context("Unknown solvent ID")?;
                ensure!(
                    !c.class.starts_with("EXCLUDED"),
                    "EXCLUDED BY USER RESTRICTION"
                );
                ensure!(
                    c.base().is_some(),
                    "INSUFFICIENT EVIDENCE. Both pure solvents require eligible balances."
                );
                c.points
                    .iter()
                    .find(|r| (r[0] - hot).abs() <= 2e-8)
                    .map(|r| r[1])
                    .context("Both pure endpoints require measurements at the hot temperature")
            };
            let (a, b) = (measured(&self.a)?, measured(&self.b)?);
            let mut csv = csv::ReaderBuilder::new()
                .has_headers(false)
                .trim(csv::Trim::All)
                .from_reader(self.values.as_bytes());
            for row in csv.records() {
                let r = row?;
                ensure!(
                    knots.len() < 256 && matches!(r.len(), 2 | 4),
                    "Use at most 256 rows with z,x or z,x,lower,upper"
                );
                let z = r[0].parse::<f64>()?;
                let x = r[1].parse::<f64>()?;
                ensure!(
                    (0.0..=1.).contains(&z) && physical(x),
                    "Check solvent fraction and x"
                );
                let bounds = if r.len() == 4 {
                    let l = r[2].parse::<f64>()?;
                    let h = r[3].parse::<f64>()?;
                    ensure!(
                        physical(l) && physical(h) && l <= x && x <= h,
                        "Bounds must bracket x inside (0,1)"
                    );
                    Some([l, h])
                } else {
                    None
                };
                knots.push(Point {
                    z,
                    x,
                    bounds,
                    class: if p.synthetic { "SIMULATED" } else { "MEASURED" }.into(),
                });
            }
            knots.sort_by(|a, b| a.z.total_cmp(&b.z));
            ensure!(
                knots.len() >= 3 && knots.windows(2).all(|x| x[1].z - x[0].z > 1e-10),
                "Require 0, 1 and distinct interior measurements"
            );
            let first = &knots[0];
            let last = knots.last().unwrap();
            ensure!(
                first.z == 0.
                    && last.z == 1.
                    && (first.x / b - 1.).abs() < 1e-10
                    && (last.x / a - 1.).abs() < 1e-10,
                "Endpoint mismatch. z=0 is pure B, z=1 is pure A. Check measured hot x."
            );
            for i in 0..=100 {
                grid.push(interpolate(&knots, i as f64 / 100.)?);
            }
        }
        ensure!(ideal.is_some() || !grid.is_empty(), "No study inputs");
        Ok(Some(ResultSet {
            profile: "measured-segment/1 + ideal-fusion/1".into(),
            knots,
            grid,
            ideal,
        }))
    }
}
fn interpolate(v: &[Point], z: f64) -> Result<Point> {
    let i = v.partition_point(|x| x.z < z);
    if i < v.len() && v[i].z == z {
        return Ok(v[i].clone());
    }
    ensure!(i > 0 && i < v.len(), "OUTSIDE SUPPORTED DOMAIN");
    let (l, h) = (&v[i - 1], &v[i]);
    let u = (z - l.z) / (h.z - l.z);
    let x = segment(l.x, h.x, u);
    let bounds = l
        .bounds
        .zip(h.bounds)
        .map(|(a, b)| [segment(a[0], b[0], u), segment(a[1], b[1], u)]);
    ensure!(
        physical(x) && bounds.is_none_or(|[a, b]| physical(a) && physical(b) && a <= x && x <= b),
        "Unsupported concentration range"
    );
    Ok(Point {
        z,
        x,
        bounds,
        class: "INTERPOLATED".into(),
    })
}
