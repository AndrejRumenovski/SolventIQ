use super::*;
use serde_json::json;
impl App {
    pub fn projects(&mut self, ui: &mut Ui) {
        let a = self.a.as_deref();
        let n = |i: usize| {
            if a.is_some() {
                i.to_string()
            } else {
                "—".into()
            }
        };
        stats(
            ui,
            &[
                ("Source rows", n(a.map_or(0, |a| a.rows.len())), INK),
                ("Candidates", n(a.map_or(0, |a| a.cases.len())), BLUE),
                (
                    "Supported balances",
                    n(a.map_or(0, |a| a.cases.iter().filter(|c| c.base().is_some()).count())),
                    SEA,
                ),
                ("Review findings", n(a.map_or(0, |a| a.issues.len())), AMBER),
            ],
        );
        panel(ui, |u| {
            u.horizontal_wrapped(|u| {
                title(u, &self.p.name);
                tag(
                    u,
                    if self.p.synthetic {
                        "Training example"
                    } else {
                        "Current project"
                    },
                    SEA,
                );
            });
            u.label(format!(
                "{}    /    {}    /    {}",
                self.p.compound, self.p.campaign, self.p.config["solute"]
            ));
            u.label(small(&self.p.description));
            if let Some(a) = &self.a {
                u.add_space(5.);
                u.columns(2,|cols|{
 cols[0].spacing_mut().item_spacing.y=2.;title(&mut cols[0],"Evidence by candidate");for c in a.cases.iter().take(9){cols[0].horizontal(|ui|{ui.allocate_ui(vec2(140.,23.),|ui|{ui.add(Label::new(self.p.label(&c.id)).truncate());});
 tag(ui,&c.class,color(&c.class));});}
 let u=&mut cols[1];title(u,"Screening review");u.label(small("Check the input basis and evidence, inspect curves, then export a review record."));
 for (i,t) in [(1,"01    Inspect data quality"),(2,"02    Review temperature fits"),(3,"03    Compare candidates"),(6,"04    Prepare report")]{if u.add_sized([u.available_width(),39.],Button::new(t)).clicked(){self.tab=i}}
 u.add_space(8.);u.label(small("Restricted models are off. Results require scientific review."));
 });
            }
        });
        panel(ui, |u| {
            title(u, "Local library");
            u.horizontal_wrapped(|u| {
                if primary(u, "New project") {
                    self.open(Project::default())
                }
                if u.button("Open demo").clicked() {
                    self.open(Project::demo())
                }
                if u.button("Duplicate").clicked() {
                    self.p.name.push_str(" copy");
                    self.dirty = true;
                    self.save("copy")
                }
                for k in ["backup", "archive"] {
                    if u.button(format!("Create {k}")).clicked() {
                        self.save(k)
                    }
                }
                if u.button("Refresh").clicked() {
                    self.refresh()
                }
            });
            self.picker(u);
            u.label(small("Import or restore a .siq file, or open measurements to map their columns. Each save creates a separate portable file."));
            u.label(small(self.folder.display().to_string()));
            let mut pick = None;
            ScrollArea::vertical().max_height(190.).show(u, |u| {
                for path in &self.list {
                    if u.selectable_label(false, path.file_name().unwrap().to_string_lossy())
                        .clicked()
                    {
                        pick = Some(path.clone())
                    }
                }
            });
            if let Some(path) = pick {
                self.restore(path)
            }
        });
    }
    pub fn data(&mut self, ui: &mut Ui) {
        panel(ui, |u| {
            u.horizontal(|u| {
                title(u, "Import measurements");
                u.label(small("CSV   /   JSON   /   XLSX"));
            });
            self.picker(u);
            u.label(small(format!("{} source files     •     {} attachments     •     One solute, method, batch and form per campaign",self.p.sources.len(),self.p.attachments.len())));
            for (i, s) in self.p.sources.iter().enumerate() {
                u.label(small(format!(
                    "{}    {}    SHA-256   {}…",
                    i + 1,
                    s.file.name,
                    &s.file.sha256[..16]
                )));
            }
        });
        if let Some(t) = &mut self.preview {
            let mut act = None;
            panel(ui, |u| {
                title(
                    u,
                    &format!(
                        "Map {} data rows   /   {}",
                        t.data.len(),
                        t.source.file.name
                    ),
                );
                u.label("Required fields are marked *. Check the first value against the scientific meaning. Map kind for mixed origins.");
                u.horizontal_wrapped(|u| {
                    if primary(u, "Append rows") {
                        act = Some(true)
                    }
                    if u.button("Replace all sources").clicked() {
                        act = Some(false)
                    }
                    if u.button("Cancel import").clicked() {
                        act = None;
                        self.msg = "Import cancelled".into()
                    }
                });
                table(u, "map", |u| {
                    header(
                        u,
                        &[
                            "Scientific field",
                            "Source column",
                            "First record",
                            "Second record",
                        ],
                    );
                    for (i, &k) in FIELDS.iter().enumerate() {
                        u.label(format!("{} {k}", if i < 12 { "*" } else { " " }));
                        let m = &mut t.source.mapping[i];
                        ComboBox::from_id_salt(("field", i))
                            .width(185.)
                            .selected_text(m.map_or("Unmapped", |j| &t.headers[j]))
                            .show_ui(u, |u| {
                                u.selectable_value(m, None, "Unmapped");
                                for (j, v) in t.headers.iter().enumerate() {
                                    u.selectable_value(m, Some(j), v);
                                }
                            });
                        for j in 0..2 {
                            u.label(
                                m.and_then(|i| t.data.get(j).map(|r| r[i].as_str()))
                                    .unwrap_or("—"),
                            );
                        }
                        u.end_row();
                    }
                });
            });
            if let Some(append) = act {
                let (mut p, src, d, a) = (
                    self.p.clone(),
                    t.source.clone(),
                    self.folder.clone(),
                    self.a.clone(),
                );
                self.job(
                    "Preserving prior information and validating import",
                    move || {
                        let before = store::save(&d, &p, a, "before")?;
                        p.parent = store::open(&before)?.parent;
                        if !append {
                            p.sources.clear()
                        }
                        if !p.study.empty(){anyhow::bail!("Clear Mixture and fusion before replacing measurements. Prior inputs saved to a before revision.")}
                        p.sources.push(src);
                        let a = Arc::new(analyze(&p)?);
                        store::save(&d, &p, Some(a.clone()), "review")?;
                        Ok(Done::Open(
                            Box::new(p),
                            Some(a),
                            "Imported and saved revision".into(),
                        ))
                    },
                );
            } else if self.msg == "Import cancelled" {
                self.preview = None
            }
            return;
        }
        let Some(a) = self.a.as_ref() else {
            ui.label("Run analysis to refresh rows and diagnostics.");
            return;
        };
        panel(ui, |u| {
            title(u, "Data quality");
            if a.issues.is_empty() {
                u.label("No automated flags. Verify the primary records.");
            }
            ScrollArea::vertical()
                .id_salt("warnings")
                .max_height(164.)
                .show(u, |u| {
                    for i in &a.issues {
                        u.horizontal_wrapped(|u| {
                            tag(u, &i.severity, color(&i.severity));
                            u.strong(&i.id);
                            u.label(&i.message);
                        });
                    }
                });
        });
        panel(ui, |u| {
            u.horizontal_wrapped(|u| {
                title(u, "Observation ledger");
                if u.add(
                    TextEdit::singleline(&mut self.search)
                        .desired_width(170.)
                        .hint_text("Filter source or ID"),
                )
                .changed()
                {
                    self.page = 0
                }
                if u.button("Previous").clicked() {
                    self.page = self.page.saturating_sub(1)
                }
                u.label(format!("Page {}", self.page + 1));
                if u.button("Next").clicked() {
                    self.page += 1
                }
            });
            u.label(small("Derived values show conversion only. A flagged row can be ineligible even when conversion succeeds."));
            let rows: Vec<_> = a
                .rows
                .iter()
                .enumerate()
                .filter(|(_, r)| {
                    self.search.is_empty()
                        || [0, 2, 3, 12]
                            .iter()
                            .any(|&i| r.fields[i].contains(&self.search))
                })
                .collect();
            self.page = self.page.min(rows.len().saturating_sub(1) / 30);
            table(u, "rows", |u| {
                header(
                    u,
                    &[
                        "Row",
                        "ID",
                        "Solvent",
                        "Temperature",
                        "Reading",
                        "K",
                        "Derived x",
                        "u(x)",
                        "Rep",
                        "Origin",
                        "Form",
                        "Batch",
                        "Method",
                        "File / row",
                    ],
                );
                for (i, r) in rows.into_iter().skip(self.page * 30).take(30) {
                    let v = &r.fields;
                    for s in [
                        format!("{}", i + 1),
                        v[0].clone(),
                        self.p.label(&v[2]),
                        format!("{} {}", v[7], v[8]),
                        format!("{} {}", v[9], v[10]),
                        fmt(r.k),
                        fmt(r.x),
                        v[14].clone(),
                        v[13].clone(),
                        v[12].clone(),
                        v[4].clone(),
                        v[5].clone(),
                        v[6].clone(),
                        format!("{}/{}", r.file, r.line),
                    ] {
                        u.label(s);
                    }
                    u.end_row();
                }
            });
        });
    }
    fn select(&mut self, ui: &mut Ui, a: &Analysis) {
        ui.horizontal_wrapped(|ui| {
            for (i, c) in a.cases.iter().enumerate() {
                ui.selectable_value(&mut self.selected, i, self.p.label(&c.id));
            }
        });
        ui.add_space(6.);
    }
    pub fn curves(&mut self, ui: &mut Ui, a: &Analysis) {
        self.select(ui, a);
        let c = &a.cases[self.selected];
        let v = &a.core["candidates"][self.selected];
        panel(ui, |u| {
            u.horizontal_wrapped(|u| {
                tag(u, &c.class, color(&c.class));
                u.checkbox(
                    &mut self.show_local,
                    RichText::new("Local log x").color(SEA),
                );
                u.checkbox(&mut self.show_fit[0], RichText::new("Fit vs T").color(BLUE));
                u.checkbox(
                    &mut self.show_fit[1],
                    RichText::new("Fit vs 1/T").color(AMBER),
                );
            });
            u.label(small(format!(
                "Local model   {}    /    Switch in Settings",
                a.core["curve"].as_str().unwrap_or_default()
            )));
            curve(u, c, a, self.show_local, self.show_fit);
            u.label(small("Circles mark input locations. Bars show supplied u(x) where available, clipped at zero. Fits are diagnostic. No calibrated interval."));
            u.horizontal_wrapped(|u| {
                for k in ["cold", "hot"] {
                    if let Some(class) = v[k]["class"].as_str() {
                        tag(u, class, color(class));
                        u.label(format!("{} K    x = {}", v[k]["k"], fmt(endpoint(&v[k]))));
                    }
                }
            });
            if c.class == "EXTRAPOLATED" {
                u.colored_label(
                    AMBER,
                    "Outside measured range. Diagnostic value only, withheld from balances.",
                );
            }
        });
        panel(ui, |u| {
            title(u, "Log residuals    /    observed minus fitted");
            for f in &c.fits {
                u.label(format!(
                    "log10 x = {:.6}  {:+.6} × {}      RMS {:.5}",
                    f.intercept,
                    f.slope,
                    if f.inverse { "1/T" } else { "T" },
                    f.rmse
                ));
            }
            table(u, "fit", |u| {
                header(
                    u,
                    &[
                        "K",
                        "Source ID",
                        "x",
                        "Supplied u(x)",
                        "Fit T",
                        "Residual",
                        "Fit 1/T",
                        "Residual",
                    ],
                );
                for &i in c.rows.iter().take(100) {
                    let r = &a.rows[i];
                    u.label(fmt(r.k));
                    u.label(&r.fields[0]);
                    u.label(fmt(r.x));
                    u.label(fmt(r.u));
                    for f in &c.fits {
                        let y = f.at(r.k.unwrap());
                        u.label(fmt(y));
                        u.label(fmt(y.map(|v| (r.x.unwrap() / v).log10())));
                    }
                    u.end_row();
                }
            });
            if c.rows.len() > 100 {
                u.label("First 100 rows. Full series in the JSON record.");
            }
        });
    }

    pub fn compare(&mut self, ui: &mut Ui, a: &Analysis) {
        panel(ui, |u| {
            u.horizontal_wrapped(|u| {
                title(u, "Review objective");
                ComboBox::from_id_salt("goal")
                    .width(204.)
                    .selected_text(&self.p.goal)
                    .show_ui(u, |u| {
                        for s in GOALS {
                            if u.selectable_value(&mut self.p.goal, s.to_owned(), s)
                                .clicked()
                            {
                                self.dirty = true;
                                self.order = match s {
                                    "Higher hot x" => 4,
                                    "Higher recovery" => 5,
                                    "Lower gross demand" => 6,
                                    "Lower solvent cost" => 7,
                                    _ => 8,
                                };
                                self.desc = matches!(self.order, 4 | 5 | 8);
                            }
                        }
                    });
                u.label(small(
                    "Click a column heading to sort. No selection is automatic.",
                ));
            });
            let mut indices: Vec<_> = (0..a.cases.len()).collect();
            let val = |i: usize| {
                let c = &a.cases[i];
                let v = &a.core["candidates"][i];
                match self.order {
                    2 => Some(c.rows.len() as f64),
                    3 => endpoint(&v["cold"]),
                    4 => endpoint(&v["hot"]),
                    5 => c.base().map(|x| x.recovery),
                    6 => c.base().and_then(|x| x.gross),
                    7 => c.base().and_then(|x| x.cost),
                    8 => c.base().map(|m| m.within as u8 as f64),
                    _ => None,
                }
            };
            indices.sort_by(|&i, &j| {
                if self.order >= 2 && val(i).is_some() != val(j).is_some() {
                    return val(j).is_some().cmp(&val(i).is_some());
                }
                let mut o = match self.order {
                    0 => a.cases[i].id.cmp(&a.cases[j].id),
                    1 => a.cases[i].class.cmp(&a.cases[j].class),
                    _ => val(i).partial_cmp(&val(j)).unwrap(),
                };
                if self.desc {
                    o = o.reverse()
                }
                o
            });
            table(u, "comparison", |u| {
                for (i, s) in [
                    "Solvent",
                    "Support",
                    "Rows",
                    "Cold x",
                    "Hot x",
                    "Recovery",
                    "kg/kg",
                    "Cost",
                    "Point  /  Box",
                ]
                .iter()
                .enumerate()
                {
                    if u.selectable_label(self.order == i, *s).clicked() {
                        self.desc = self.order == i && !self.desc;
                        self.order = i;
                    }
                }
                u.end_row();

                for i in indices {
                    let c = &a.cases[i];
                    let v = &a.core["candidates"][i];
                    let b = c.base();
                    if u.link(self.p.label(&c.id)).clicked() {
                        self.selected = i;
                        self.tab = 2
                    }
                    tag(u, &c.class, color(&c.class));
                    u.label(c.rows.len().to_string());
                    for s in [
                        fmt(endpoint(&v["cold"])),
                        fmt(endpoint(&v["hot"])),
                        pct(b.map(|m| m.recovery)),
                        fmt(b.and_then(|m| m.gross)),
                        fmt(b.and_then(|m| m.cost)),
                    ] {
                        u.label(s);
                    }
                    u.vertical(|u| {
                        u.label(b.map_or("—", |m| if m.within { "Within" } else { "Outside" }));
                        u.label(small(c.joint_status(v, &self.p.config)));
                    });
                    u.end_row();
                }
            });
            u.label(small("Point limits and joint box include inventory. Unresolved means missing bounds. No confidence guarantee. Click a candidate to inspect."));
        });
        panel(ui, |u| {
            u.horizontal_wrapped(|u| {
                title(u, "Recovery and demand");
                tag(u, "Pareto within limits", SEA);
                tag(u, "Dominated", BLUE);
                tag(u, "Outside limits", AMBER);
            });
            frontier(u, a);
        });
    }
    pub fn balance(&mut self, ui: &mut Ui, a: &Analysis) {
        self.select(ui, a);
        let c = &a.cases[self.selected];
        panel(ui, |u| {
            title(u, "Equilibrium inputs");
            u.horizontal_wrapped(|u| {
                number(u, "Feed mol", &mut self.p.feed_mol, 0.1);
                for (k, t, s) in [
                    ("loading", "Loading", 0.01),
                    ("hot_k", "Hot K", 0.5),
                    ("cold_k", "Cold K", 0.5),
                    ("floor", "Recovery floor", 0.01),
                    ("max_gross_kg_kg", "Gross limit kg/kg", 0.1),
                ] {
                    jnum(u, t, &mut self.p.config[k], s)
                }
                let mut active = self.p.inventory_kg.is_some();
                if u.checkbox(&mut active, "Limit inventory").changed() {
                    self.p.inventory_kg = active.then_some(0.)
                }
                if let Some(x) = self.p.inventory_kg.as_mut() {
                    number(u, "kg", x, 0.1)
                }
            });
            u.label(small("Loading is the initial solute-to-solvent molar ratio divided by hot saturation. Edit endpoint observations in Experimental data."));
        });
        let Some(m) = c.base() else {
            tag(ui, &c.class, color(&c.class));
            ui.label("Balance withheld. Inspect evidence in Experimental planning.");
            return;
        };
        stats(
            ui,
            &[
                ("Recovery", pct(Some(m.recovery)), SEA),
                ("Crystal mol", fmt(Some(m.crystal_mol)), INK),
                ("Dissolved mol", fmt(Some(m.dissolved_mol)), INK),
                ("Solvent kg", fmt(Some(m.solvent_kg)), BLUE),
            ],
        );
        panel(ui, |u| {
            u.horizontal(|u| {
                title(u, "Local sensitivity");
                tag(u, &c.class, color(&c.class));
                tag(
                    u,
                    if m.within {
                        "Within point limits"
                    } else {
                        "Outside point limits"
                    },
                    if m.within { SEA } else { AMBER },
                );
            });
            table(u, "cases", |u| {
                header(
                    u,
                    &[
                        "Scenario",
                        "Loading",
                        "Hot x",
                        "Cold x",
                        "Recovery",
                        "Crystal mol",
                        "Solvent kg",
                        "Gross kg/kg",
                    ],
                );
                for (i, x) in c.scenarios.iter().enumerate() {
                    u.label(["Base", "Loading −10%", "Hot x −1%", "Cold x +1%"][i]);
                    for s in [
                        fmt(Some(x.loading)),
                        fmt(Some(x.hot_x)),
                        fmt(Some(x.cold_x)),
                        pct(Some(x.recovery)),
                        fmt(Some(x.crystal_mol)),
                        fmt(Some(x.solvent_kg)),
                        fmt(x.gross),
                    ] {
                        u.label(s);
                    }
                    u.end_row();
                }
            });
            u.add_space(8.);
            let case = &a.cases[self.selected];
            if let Some(max) = case.maximum_charge_kg {
                let text = match case.inventory_robust {
                    Some(false) => "Inventory may be exceeded",
                    Some(true) => "Within inventory",
                    None => "No inventory limit supplied",
                };
                u.colored_label(
                    if case.inventory_robust == Some(false) {
                        RED
                    } else {
                        INK
                    },
                    format!("Maximum charge within bounds    {max:.4} kg    /    {text}"),
                );
            }
            let q = &a.core["candidates"][self.selected]["uncertainty"];
            if let Some(b) = q["recovery"].as_array() {
                u.label(format!(
                    "User joint bounds imply {} to {} recovery. Coverage unverified.",
                    pct(b[0].as_f64()),
                    pct(b[1].as_f64())
                ));
            } else {
                u.label(format!("Uncertainty   {q}"));
            }
            u.label(small("Fixed solvent, single liquid and unchanged unsolvated solid at equilibrium. Scenarios are synthetic sensitivities."));
            u.label(small("No prediction of isolated yield, nucleation, growth, polymorph, particle size, filtration or safety."));
        });
    }
    pub fn plan(&mut self, ui: &mut Ui, a: &Analysis) {
        panel(ui, |u| {
            title(u, "Evidence required for review");
            u.label("Use the same form, equilibrium protocol and approved temperature window. These are record checks. No active-learning policy or savings claim has qualified.");
            u.horizontal_wrapped(|u| {
                if primary(u, "Import follow-up") {
                    self.tab = 1
                }
                if u.button("Save decision snapshot").clicked() {
                    self.save("before")
                }
            });
        });
        panel(ui, |u| {
            for (i, c) in a.cases.iter().enumerate() {
                if !c.tasks.is_empty() {
                    u.horizontal_wrapped(|u| {
                        if u.link(self.p.label(&c.id)).clicked() {
                            self.tab = 2;
                            self.selected = i
                        }
                        tag(u, &c.class, color(&c.class));
                    });
                    for t in &c.tasks {
                        u.label(t);
                    }
                    u.separator();
                }
            }
            u.label(small("Excluded candidates are omitted. Save the evidence and notes before recording new outcomes."));
        });
    }
    pub fn reports(&mut self, ui: &mut Ui, a: &Analysis) {
        panel(ui, |u| {
            title(u, "Scientific review package");
            u.label(format!(
                "{}   /   {} candidates    /    {} observations    /    {} findings",
                self.p.compound,
                a.cases.len(),
                a.rows.len(),
                a.issues.len()
            ));
            u.label(small("Native PDF with curves, endpoint evidence, scenarios and source ledger. JSON includes exact input bytes, attachments and model configuration."));
            u.add_space(9.);
            u.horizontal_wrapped(|u| {
                if primary(u, "Export PDF + JSON") {
                    let (d, p, a) = (self.folder.clone(), self.p.clone(), self.a.clone().unwrap());
                    self.job("Writing scientific record", move || {
                        store::save(&d, &p, Some(a.clone()), "review")?;
                        Ok(Done::Report(report::export(&d, &p, &a)?))
                    })
                }
                if u.button("Export profile").clicked() {
                    let d = self.folder.clone();
                    let c = registry::Curve::load(&self.p.config).unwrap();
                    self.job("Exporting profile", move || {
                        let name = format!("Profile-{}.siqm", store::stamp());
                        store::publish(&d.join(&name), &registry::portable(c)?)?;
                        Ok(Done::ProfileWritten(name))
                    });
                }
                if u.button("Export portable project").clicked() {
                    self.save("backup")
                }
            });
            u.label(small(self.folder.display().to_string()));
            u.colored_label(AMBER, "Confidential files. Share only with permission.");
        });
        panel(ui, |u| {
            title(u, "Calculation record");
            for (label, s) in [
                ("Workbench", a.version.clone()),
                ("Engine", a.core["engine"].to_string()),
                ("Curve", a.core["curve"].to_string()),
                ("Config SHA-256", a.core["config_sha256"].to_string()),
                ("Mapped SHA-256", a.core["csv_sha256"].to_string()),
            ] {
                u.horizontal_wrapped(|u| {
                    u.label(small(label));
                    u.monospace(s);
                });
            }
            u.separator();
            u.label("Notes and open questions");
            if u.add(
                TextEdit::multiline(&mut self.p.notes)
                    .desired_width(f32::INFINITY)
                    .desired_rows(3),
            )
            .changed()
            {
                self.dirty = true;
            }
        });
    }
    pub fn settings(&mut self, ui: &mut Ui) {
        panel(ui, |u| {
            title(u, "Project and compound");
            let mut model = registry::Curve::load(&self.p.config).expect("validated model");
            let initial = model;
            u.horizontal_wrapped(|u| {
                u.label("Interpolation");
                for option in registry::profiles() {
                    u.selectable_value(&mut model, option.id, option.label)
                        .on_hover_text(option.limits);
                }
            });
            if model != initial {
                self.p.config["curve"] = serde_json::json!(model);
            }
            u.label(small(format!(
                "{}   •   Exact measurements take priority. Recheck joint bounds after edits.",
                self.p
                    .config
                    .get("curve")
                    .and_then(|v| v.as_str())
                    .unwrap_or("local-logx/1")
            )));
            u.horizontal_wrapped(|u| {
                field(u, "Project", &mut self.p.name, 198.);
                field(u, "Compound", &mut self.p.compound, 170.);
                field(u, "Campaign", &mut self.p.campaign, 184.);
            });
            u.horizontal_wrapped(|u| {
                field(u, "Description", &mut self.p.description, 500.);
            });
            let c = &mut self.p.config;
            u.horizontal_wrapped(|u| {
                string(u, "Solute SMILES", &mut c["solute"], 190.);
                jnum(u, "g/mol", &mut c["solute_g_mol"], 0.01);
                string(u, "Form", &mut c["form"], 90.);
                string(u, "Batch", &mut c["batch"], 94.);
                string(u, "Method", &mut c["method"], 116.);
            });
            u.horizontal_wrapped(|u| {
                for (k, t) in [
                    ("cold_k", "Cold K"),
                    ("hot_k", "Hot K"),
                    ("loading", "Loading"),
                    ("floor", "Recovery floor"),
                    ("max_gross_kg_kg", "Gross kg/kg limit"),
                ] {
                    jnum(u, t, &mut c[k], 0.01)
                }
            });
            if self.p.sources.is_empty() {
                u.checkbox(&mut self.p.synthetic, "Simulated records");
            }
            u.label(small("Data origin locks after import. Start a new project for real data. Confirm all numeric settings before use."));
        });
        panel(ui, |u| {
            title(u, "Candidate register");
            u.label(small("Expand each row for restrictions and supporting records. New candidates start excluded. These are user attestations."));
            let Some(list) = self.p.config["candidates"].as_array_mut() else {
                return;
            };
            for (i, s) in list.iter_mut().enumerate() {
                let id = s["id"].as_str().unwrap_or_default().to_owned();
                let name = self.p.names.entry(id.clone()).or_default();
                let mut allowed = s["allowed"] == true;
                CollapsingHeader::new(format!("{}     {}      /     {}      /     {}",id,name,s["smiles"],if allowed{"Listed"}else{"Excluded"})).id_salt(i).show(u,|u|{
 u.horizontal_wrapped(|u|{
 string(u,"ID",&mut s["id"],55.);field(u,"Name",name,130.);string(u,"SMILES",&mut s["smiles"],120.);jnum(u,"g/mol",&mut s["g_mol"],0.01);u.checkbox(&mut allowed,"Permitted");s["allowed"]=allowed.into();});
 let mut price=self.p.prices.contains_key(&id);
 u.horizontal_wrapped(|u|{if u.checkbox(&mut price,"Cost per kg").changed()&&!price{self.p.prices.remove(&id);}
 if price{number(u,"Local currency",self.p.prices.entry(id.clone()).or_default(),0.1)}
 if s["evidence"].is_null()&&u.button("Document assumptions").clicked(){s["evidence"]=json!({"record":"","window_k":[0.,0.],"site":false,"environmental":false,"compatibility":false,"safety":false,"single_liquid":false,"equilibrium":false,"identity":false,"unchanged_unsolvated_solid":false})}
 });
 let e=&mut s["evidence"];
 if e.is_object(){u.horizontal_wrapped(|u|{string(u,"Record",&mut e["record"],215.);jnum(u,"Low K",&mut e["window_k"][0],0.1);jnum(u,"High K",&mut e["window_k"][1],0.1);});
 u.horizontal_wrapped(|u|{for k in ["identity","unchanged_unsolvated_solid","equilibrium","single_liquid","safety","environmental","compatibility","site"]{let mut b=e[k]==true;u.checkbox(&mut b,k.replace('_'," "));e[k]=b.into();}});}
 let mut bounds=s["bounds"].is_object();
 if u.checkbox(&mut bounds,"Supply joint endpoint bounds (unverified)").changed(){s["bounds"]=if bounds{json!({"record":"","cold_x":[0.,0.],"hot_x":[0.,0.],"max_log10_width":0.})}else{serde_json::Value::Null}}
 if bounds{let b=&mut s["bounds"];u.horizontal_wrapped(|u|{string(u,"Source",&mut b["record"],154.);for k in ["cold_x","hot_x"]{for j in 0..2{jnum(u,if j==0{k}else{"to"},&mut b[k][j],0.0001)}}jnum(u,"Max log width",&mut b["max_log10_width"],0.01);});}
 });
            }
            if list.len() < 128 && u.button("+   Add candidate").clicked() {
                list.push(json!({"id":format!("S{}",list.len()+1),"smiles":"","allowed":false,"g_mol":0.,"evidence":null}))
            }
        });
        panel(ui, |u| {
            title(u, "Local session");
            u.label(small("Offline by design. No automatic model training or telemetry. No built-in encryption. Keep backups in an approved location."));
            if u.add(Slider::new(&mut self.zoom, 0.85..=1.25).text("Interface scale"))
                .drag_stopped()
            {
                u.ctx().set_zoom_factor(self.zoom)
            }
        });
    }
}
