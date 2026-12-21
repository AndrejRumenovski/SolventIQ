//! Paginated vector report. ASCII plus explicit Unicode escapes keep base-font output portable.
use super::*;
use std::fmt::Write;
const NAVY: &str = "0.06 0.16 0.23";
const TEAL: &str = "0.01 0.46 0.45";
const BLUE: &str = "0.23 0.37 0.85";
fn safe(s: &str) -> std::borrow::Cow<'_, str> {
    if s.bytes().all(|b| b.is_ascii_graphic() || b == b' ') {
        return std::borrow::Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii_graphic() || c == ' ' {
            out.push(c)
        } else {
            out.extend(c.escape_unicode())
        }
    }
    std::borrow::Cow::Owned(out)
}
fn label(page: &mut String, x: f64, y: f64, size: usize, color: &str, font: usize, s: &str) {
    write!(page, "BT /F{font} {size} Tf {color} rg {x:.1} {y:.1} Td (").unwrap();
    for c in safe(s).chars() {
        if matches!(c, '\\' | '(' | ')') {
            page.push('\\');
        }
        page.push(c);
    }
    page.push_str(") Tj ET\n");
}
struct Doc {
    pages: Vec<String>,
    y: f64,
    synthetic: bool,
}
impl Doc {
    fn page(&mut self, title: &str) {
        let mut page = String::from(
            "0.06 0.16 0.23 rg 0 770 595 72 re f\n0.02 0.69 0.61 rg 0 766 595 4 re f\n",
        );
        label(
            &mut page,
            36.,
            813.,
            11,
            "1 1 1",
            2,
            "SolventIQ     /     WORKBENCH",
        );
        label(&mut page, 36., 785., 17, "1 1 1", 2, title);
        label(
            &mut page,
            396.,
            813.,
            9,
            "0.5 0.97 0.89",
            2,
            if self.synthetic {
                "SIMULATED   /   TRAINING ONLY"
            } else {
                "CONFIDENTIAL   /   REVIEW"
            },
        );
        label(&mut page,36.,26.,9,NAVY,1,"Equilibrium only. No yield, safety or process recommendation. See paired JSON for exact records.");
        label(
            &mut page,
            532.,
            26.,
            9,
            TEAL,
            2,
            &format!("{:02}", self.pages.len() + 1),
        );
        self.pages.push(page);
        self.y = 738.;
    }
    fn space(&mut self, n: f64) {
        if self.y - n < 44. {
            self.page("Review record   /   continued")
        }
    }
    fn section(&mut self, t: &str) {
        self.space(51.);
        self.y -= 7.;
        label(self.pages.last_mut().unwrap(), 36., self.y, 13, TEAL, 2, t);
        self.y -= 20.;
    }
    fn line(&mut self, t: impl AsRef<str>) {
        let z = safe(t.as_ref());
        for chunk in z.as_bytes().chunks(104) {
            self.space(13.);
            label(
                self.pages.last_mut().unwrap(),
                36.,
                self.y,
                8,
                NAVY,
                3,
                std::str::from_utf8(chunk).unwrap(),
            );
            self.y -= 13.;
        }
    }
    fn curve(&mut self, c: &Case) {
        if c.fits.len() != 2 {
            return;
        }
        self.space(176.);
        let p = self.pages.last_mut().unwrap();
        let y = self.y - 130.;
        let lo = c.points[0][0];
        let hi = c.points.last().unwrap()[0];
        let max = c
            .points
            .iter()
            .map(|p| p[1])
            .chain(
                c.fits
                    .iter()
                    .flat_map(|f| [f.at(lo).unwrap(), f.at(hi).unwrap()]),
            )
            .fold(0., f64::max)
            * 1.05;
        for i in 0..=4 {
            let a = i as f64 / 4.;
            let yy = y + 122. * a;
            writeln!(p, "0.84 0.88 0.9 RG 0.5 w 110 {yy} m 550 {yy} l S").unwrap();
            label(p, 36., yy - 3., 8, NAVY, 3, &format!("{:.3e}", max * a));
            label(
                p,
                100. + a * 440.,
                y - 14.,
                8,
                NAVY,
                3,
                &format!("{:.1}", lo + (hi - lo) * a),
            );
        }
        for (f, color) in c.fits.iter().zip([TEAL, BLUE]) {
            writeln!(p, "{color} RG 1.5 w").unwrap();
            for i in 0..=100 {
                let a = i as f64 / 100.;
                let yy = y + 122. * f.at(lo + (hi - lo) * a).unwrap() / max;
                writeln!(
                    p,
                    "{:.2} {yy:.2} {}",
                    110. + a * 440.,
                    if i == 0 { "m" } else { "l" }
                )
                .unwrap()
            }
            p.push_str("S\n")
        }
        for [k, v] in &c.points {
            writeln!(
                p,
                "{NAVY} rg {:.2} {:.2} 5 5 re f",
                107.5 + 440. * (k - lo) / (hi - lo),
                y + 122. * v / max - 2.5
            )
            .unwrap()
        }
        label(
            p,
            36.,
            y - 31.,
            9,
            NAVY,
            1,
            "Solute x vs T (K)    /    Squares = inputs",
        );
        label(p, 241., y - 31., 9, TEAL, 2, "log x vs T");
        label(
            p,
            340.,
            y - 31.,
            9,
            BLUE,
            2,
            "log x vs 1/T     (diagnostic fits)",
        );
        self.y -= 177.;
    }
    fn finish(self) -> Vec<u8> {
        let n = self.pages.len();
        let mut objs = vec![
            "<< /Type /Catalog /Pages 2 0 R >>".into(),
            format!(
                "<< /Type /Pages /Count {n} /Kids [{}] >>",
                (0..n)
                    .map(|i| format!("{} 0 R ", 6 + 2 * i))
                    .collect::<String>()
            ),
        ];
        for f in ["Helvetica", "Helvetica-Bold", "Courier"] {
            objs.push(format!("<< /Type /Font /Subtype /Type1 /BaseFont /{f} >>"))
        }
        for page in self.pages {
            objs.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R >> >> /Contents {} 0 R >>",objs.len()+2));
            objs.push(format!(
                "<< /Length {} >>\nstream\n{page}endstream",
                page.len()
            ))
        }
        let mut pdf = String::with_capacity(
            objs.iter().map(String::len).sum::<usize>() + 64 * objs.len() + 256,
        );
        pdf.push_str("%PDF-1.4\n");
        let size = objs.len() + 1;
        let mut refs = format!("xref\n0 {size}\n0000000000 65535 f \n");
        for (i, obj) in objs.into_iter().enumerate() {
            writeln!(refs, "{:010} 00000 n ", pdf.len()).unwrap();
            writeln!(pdf, "{} 0 obj\n{}\nendobj", i + 1, obj).unwrap()
        }
        let start = pdf.len();
        write!(
            pdf,
            "{refs}trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n"
        )
        .unwrap();
        pdf.into_bytes()
    }
}
fn decimal(x: Option<f64>) -> String {
    x.map_or("-".into(), |v| {
        if v.abs() < 1e-5 {
            format!("{v:.6e}")
        } else {
            format!("{v:.7}")
        }
    })
}
pub fn pdf(p: &Project, a: &Analysis, utc: &str) -> Vec<u8> {
    let mut d = Doc {
        pages: vec![],
        y: 0.,
        synthetic: p.synthetic,
    };
    d.page("01    /    Solvent comparison");
    d.section("Campaign");
    d.line(format!(
        "{}    /    {}    /    {}",
        p.name, p.compound, p.campaign
    ));
    d.line(&p.description);
    d.line(format!(
        "UTC {utc}   Workbench {}   Review {}   {}   global OLS/1",
        a.version, a.core["engine"], a.core["curve"]
    ));
    let config = &p.config;
    d.line(format!(
        "Solute {}   {} g/mol   Form {}   Batch {}   Method {}",
        config["solute"], config["solute_g_mol"], config["form"], config["batch"], config["method"]
    ));
    d.line(format!(
        "{}    {} to {} K    {} mol    Loading {}    Inventory {} kg",
        p.goal,
        config["hot_k"],
        config["cold_k"],
        p.feed_mol,
        config["loading"],
        decimal(p.inventory_kg)
    ));
    d.line(format!(
        "Recovery floor {}     Gross ceiling {} kg solvent/kg crystal",
        config["floor"], config["max_gross_kg_kg"]
    ));
    d.section("Equilibrium    /    derived point estimates");
    d.line("ID           Endpoint support                   Recovery    Gross kg/kg    Charge kg    Within limits");
    for c in &a.cases {
        let val = c
            .base()
            .map(|m| {
                format!(
                    "{:>7.2}%    {:>11}    {:>9.3}     {}",
                    m.recovery * 100.,
                    m.gross.map_or("-".into(), |v| format!("{v:.4}")),
                    m.solvent_kg,
                    m.within
                )
            })
            .unwrap_or_else(|| "withheld".into());
        d.line(format!("{:12} {:34} {val}", c.id, c.class))
    }
    d.section("Interpretation");
    let interpolation = match a.core["curve"].as_str() {
        Some("local-logx/1") => "Local interpolation uses log10 x linear in K.",
        Some("local-reciprocal-logx/1") => "Local interpolation uses log10 x linear in 1/K.",
        _ => "Unrecognized interpolation profile. Recompute before use.",
    };
    for s in [
        "MEASURED means an exact input location. In training all observations and permissions are simulated.",
        "Closed system. One unchanged unsolvated solid, single liquid, equilibrium, no workup losses.",
        "Use q=x/(1-x), solvent=feed/(loading*q_hot), crystals=max(0,feed-solvent*q_cold).",
        &format!("{interpolation} Extrapolations never enter balances."),
        "OLS fits use all distinct temperatures. Scatter and supplied bounds have no coverage guarantee.",
        "The inventory limit applies to each scenario separately. Cost means charge times price only.",
    ] {
        d.line(s)
    }
    d.section("Findings");
    for i in &a.issues {
        d.line(format!("{}   {}   {}", i.severity, i.id, i.message))
    }
    d.section("Reviewer notes");
    d.line(&p.notes);
    for (c, v) in a.cases.iter().zip(a.core["candidates"].as_array().unwrap()) {
        d.space(if c.fits.len() == 2 { 310. } else { 110. });
        d.section(&format!(
            "Candidate    /    {}",
            safe(&c.id).chars().take(28).collect::<String>()
        ));
        d.line(format!("{}     {}", p.label(&c.id), c.class));
        let s = config["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == c.id)
            .unwrap();
        d.line(format!(
            "Structure {}    {} g/mol   Listed {}   Source rows {}",
            s["smiles"],
            s["g_mol"],
            s["allowed"],
            c.rows.len()
        ));
        let e = &s["evidence"];
        if e.is_object() {
            d.line(format!(
                "Review {}    Permitted window {} K",
                e["record"], e["window_k"]
            ));
            for (name, value) in e.as_object().unwrap() {
                if value == false {
                    d.line(format!("Unconfirmed or denied   {name}"))
                }
            }
        }
        d.curve(c);
        for k in ["cold", "hot"] {
            if !v[k].is_null() {
                let q = &v[k];
                d.line(format!(
                    "{k:4}  {} K    {:24}  x {}    Input rows {}",
                    q["k"],
                    q["class"].as_str().unwrap_or("-"),
                    decimal(endpoint(q)),
                    q["rows"]
                ));
                if let (Some(x), Some(y)) =
                    (q["linear_inverse_T_x"].as_f64(), q["linear_T_x"].as_f64())
                {
                    d.line(format!("      Linear T {y:.7e}    Reciprocal {x:.7e}    Model spread has no coverage guarantee."))
                }
            }
        }
        if let Some(m) = c.base() {
            let q = &v["uncertainty"];
            if let Some(b) = q["recovery"].as_array() {
                d.line(format!(
                    "User bounds {}    Recovery {} to {}   Coverage unverified",
                    s["bounds"]["record"],
                    decimal(b[0].as_f64()),
                    decimal(b[1].as_f64())
                ));
            } else {
                d.line(format!(
                    "No validated joint interval. {}",
                    q["reason"].as_str().unwrap_or("")
                ))
            }
            if let Some(max) = c.maximum_charge_kg {
                d.line(format!(
                    "Maximum charge within bounds {max:.6} kg    Inventory {}",
                    match c.inventory_robust {
                        Some(true) => "within limit",
                        Some(false) => "can exceed limit",
                        None => "unspecified",
                    }
                ));
            }
            if let Some(cost) = m.cost {
                d.line(format!(
                    "Solvent charge cost {cost:.3} local units at {} per kg",
                    p.prices[&c.id]
                ))
            }
        }
        for f in &c.fits {
            d.line(format!(
                "OLS {}    intercept {:.6}    slope {:.6}    residual RMS {:.5} log10",
                if f.inverse { "1/K" } else { "K" },
                f.intercept,
                f.slope,
                f.rmse
            ))
        }
        if !c.scenarios.is_empty() {
            if let Some(v) = a.core["candidates"]
                .as_array()
                .and_then(|rows| rows.iter().find(|r| r["id"] == c.id))
            {
                d.line(format!(
                    "Joint limits including inventory   {}   (unverified coverage)",
                    c.joint_status(v, &p.config)
                ));
            }
            d.line("Base then sensitivities   Load      Hot x     Cold x   Crystal mol   Dissolved mol    Recovery")
        }
        for (i, m) in c.scenarios.iter().enumerate() {
            d.line(format!(
                "{:<24} {:>6.3}   {:>9.3e}  {:>9.3e}  {:>11.5}   {:>12.5}    {:>7.2}%",
                ["Point", "Loading -10%", "Hot x -1%", "Cold x +1%"][i],
                m.loading,
                m.hot_x,
                m.cold_x,
                m.crystal_mol,
                m.dissolved_mol,
                100. * m.recovery
            ))
        }
        for s in &c.tasks {
            d.line(s)
        }
    }
    if let Some(s) = &a.study {
        d.section("Mixture and fusion review");
        d.line(&s.profile);
        if let Some([l, h]) = s.ideal {
            d.line(format!("DERIVED ideal x cold {l:.8e}, hot {h:.8e}. Reference only, no activity correction."));
            d.line(format!(
                "Tm {} K, heat {} J/mol, liquid-solid Cp {} J/mol/K. {}",
                p.study.melting, p.study.heat, p.study.cp, p.study.thermal_record
            ));
        }
        if !s.knots.is_empty() {
            d.line(format!(
                "{} K. {} fraction of {} in {} + {} (solvent only). {}",
                p.config["hot_k"], p.study.basis, p.study.a, p.study.a, p.study.b, p.study.source
            ));
            d.line(
                "Local log x segments. Input bounds only. No model error, phase or optimum claim.",
            );
            for row in s.knots.iter().chain(
                s.grid
                    .iter()
                    .step_by(10)
                    .filter(|x| x.class == "INTERPOLATED"),
            ) {
                d.line(format!(
                    "{:14} z={:.6} x={:.8e}   bounds {:?}",
                    row.class, row.z, row.x, row.bounds
                ));
            }
        }
    }
    d.page("02    /    Source ledger");
    d.line("Global row -> source file and data record (one based). u_x is supplied absolute uncertainty in x.");
    d.line("Normalized values are arithmetic only. Refer to candidate eligibility before interpretation.");
    for (i, s) in p.sources.iter().enumerate() {
        d.line(format!(
            "File {}   {}   SHA256 {}",
            i + 1,
            s.file.name,
            s.file.sha256
        ))
    }
    d.line("Row   File/line   Source   ID     Temperature    Original value     Derived K and x      u_x");
    for (i, r) in a.rows.iter().enumerate() {
        let t = &r.fields;
        d.line(format!(
            "{:<5} {}/{}     {}    {}    {} {}    {} {}   ->   {}  {}    {}",
            i + 1,
            r.file,
            r.line,
            t[0],
            t[2],
            t[7],
            t[8],
            t[9],
            t[10],
            decimal(r.k),
            decimal(r.x),
            t[14]
        ));
        d.line(format!(
            "      {}  {}   {}  {}  {}   Rep {}    {}   {}   {}",
            t[1], t[3], t[4], t[5], t[6], t[13], t[12], t[15], t[16]
        ))
    }
    d.finish()
}
pub fn export(dir: &std::path::Path, p: &Project, a: &Analysis) -> Result<String> {
    let stamp = store::stamp();
    a.validate_inputs(p)?;
    let title = format!("Review-{stamp}");
    let utc =
        time::OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339)?;
    #[derive(Serialize)]
    struct Export<'a> {
        utc: &'a str,
        project: &'a Project,
        analysis: &'a Analysis,
        model: registry::Profile,
    }
    let model = registry::Curve::load(&p.config)?;
    ensure!(
        serde_json::to_value(model)? == a.core["curve"] && p.config == a.core["configuration"],
        "Run analysis after configuration changes"
    );
    let data = serde_json::to_vec(&Export {
        utc: &utc,
        project: p,
        analysis: a,
        model: model.profile(),
    })?;
    let pdf = pdf(p, a, &utc);
    store::publish(&dir.join(format!("{title}.json")), &data)?;
    store::publish(&dir.join(format!("{title}.pdf")), &pdf)?;
    Ok(title)
}
