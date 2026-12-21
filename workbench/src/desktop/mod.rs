use anyhow::Result;
use eframe::egui::{self as eg, *};
use solventiq_workbench::*;
use std::{
    path::PathBuf,
    sync::{mpsc, Arc},
    time::Duration,
};
mod charts;
mod studies;
mod views;
use charts::*;
const INK: Color32 = Color32::from_rgb(23, 46, 66);
const SEA: Color32 = Color32::from_rgb(1, 112, 111);
const AQUA: Color32 = Color32::from_rgb(70, 216, 191);
const MUTED: Color32 = Color32::from_rgb(80, 101, 119);
const LINE: Color32 = Color32::from_rgb(216, 225, 230);
const BG: Color32 = Color32::from_rgb(242, 246, 248);
const BLUE: Color32 = Color32::from_rgb(65, 89, 197);
const AMBER: Color32 = Color32::from_rgb(159, 82, 14);
const RED: Color32 = Color32::from_rgb(164, 53, 50);
const WHITE: Color32 = Color32::WHITE;
const NAV: [&str; 9] = [
    "Projects",
    "Experimental data",
    "Solubility analysis",
    "Solvent comparison",
    "Crystallization",
    "Experimental planning",
    "Reports",
    "Settings",
    "Mixture and fusion",
];
const SUB: [&str; 9] = [
    "Open a saved revision or start a local screening campaign.",
    "Map source columns and inspect records before interpreting the data.",
    "Inspect measurements, local interpolation and diagnostic fits.",
    "Compare approved candidates under your stated objective.",
    "Check a closed equilibrium balance and perturb its inputs.",
    "Resolve evidence gaps before drawing conclusions.",
    "Preserve the calculation record and a readable review copy.",
    "Define campaign, chemical identities and site restrictions.",
    "Interpolate a measured binary series or calculate an ideal solid reference. Neither calculation selects a solvent.",
];
fn small(s: impl Into<String>) -> RichText {
    RichText::new(s).size(13.).color(MUTED)
}
fn title(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).strong().size(18.).color(INK));
    ui.add_space(3.);
}
fn panel(ui: &mut Ui, f: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(WHITE)
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(10)
        .inner_margin(18)
        .show(ui, |u| {
            u.set_min_width(u.available_width());
            f(u);
        });
    ui.add_space(7.);
}
fn primary(ui: &mut Ui, t: &str) -> bool {
    ui.add(
        Button::new(RichText::new(t).strong().color(WHITE))
            .fill(SEA)
            .min_size(vec2(0., 34.)),
    )
    .clicked()
}
fn tag(ui: &mut Ui, t: &str, c: Color32) {
    Frame::new()
        .fill(c.gamma_multiply(0.09))
        .corner_radius(5)
        .inner_margin(Margin::symmetric(8, 4))
        .show(ui, |u| {
            u.label(RichText::new(t).size(12.).strong().color(c));
        });
}
fn color(s: &str) -> Color32 {
    if s.contains("INVALID") || s == "Block" {
        RED
    } else if s == "MEASURED" || s == "Within" {
        SEA
    } else if s == "INTERPOLATED" {
        BLUE
    } else if s.starts_with("EXCLUDED") {
        MUTED
    } else {
        AMBER
    }
}
fn fmt(x: Option<f64>) -> String {
    x.map_or_else(
        || "—".into(),
        |n| {
            if n != 0. && (n.abs() < 0.001 || n.abs() > 10000.) {
                format!("{n:.3e}")
            } else {
                format!("{n:.5}")
            }
        },
    )
}
fn pct(x: Option<f64>) -> String {
    x.map_or_else(|| "—".into(), |n| format!("{:.2}%", n * 100.))
}
fn header(ui: &mut Ui, labels: &[&str]) {
    for &s in labels {
        ui.label(small(s).strong());
    }
    ui.end_row()
}
fn table(ui: &mut Ui, id: &str, f: impl FnOnce(&mut Ui)) {
    ScrollArea::horizontal()
        .id_salt(id)
        .auto_shrink([false, true])
        .show(ui, |u| {
            Grid::new(id)
                .striped(true)
                .min_row_height(30.)
                .spacing([19., 6.])
                .show(u, f);
        });
}
fn field(ui: &mut Ui, label: &str, s: &mut String, w: f32) {
    ui.label(small(label));
    ui.add(TextEdit::singleline(s).desired_width(w));
}
fn number(ui: &mut Ui, label: &str, x: &mut f64, speed: f64) {
    ui.label(small(label));
    ui.add(DragValue::new(x).speed(speed).max_decimals(8));
}
fn jnum(ui: &mut Ui, label: &str, x: &mut serde_json::Value, speed: f64) {
    let mut n = x.as_f64().unwrap_or_default();
    number(ui, label, &mut n, speed);
    if x.as_f64() != Some(n) {
        *x = n.into();
    }
}
fn string(ui: &mut Ui, label: &str, x: &mut serde_json::Value, w: f32) {
    let mut t = x.as_str().unwrap_or_default().to_owned();
    field(ui, label, &mut t, w);
    *x = t.into();
}
fn key(p: &Project) -> String {
    hash(
        &serde_json::to_vec(&(
            &p.config,
            &p.prices,
            p.feed_mol,
            p.inventory_kg,
            &p.name,
            &p.compound,
            &p.campaign,
            p.synthetic,
            &p.description,
            &p.study,
            &p.names,
        ))
        .expect("serializable settings"),
    )
}
enum Done {
    ProfileWritten(String),
    Profile(registry::Curve),
    Open(Box<Project>, Option<Arc<Analysis>>, String),
    Saved(String),
    Table(Table),
    Attachment(Arc<FileData>),
    Report(String),
}
type Pending = mpsc::Receiver<Result<Done>>;
struct App {
    p: Project,
    a: Option<Arc<Analysis>>,
    tab: usize,
    selected: usize,
    folder: PathBuf,
    list: Vec<PathBuf>,
    msg: String,
    path: String,
    preview: Option<Table>,
    pending: Option<Pending>,
    progress: Option<Arc<std::sync::atomic::AtomicUsize>>,
    page: usize,
    order: usize,
    desc: bool,
    show_fit: [bool; 2],
    show_local: bool,
    dirty: bool,
    confirm: Option<Option<Project>>,
    quit: bool,
    err: bool,
    search: String,
    zoom: f32,
}
impl App {
    fn refresh(&mut self) {
        match store::revisions(&self.folder) {
            Ok(v) => self.list = v,
            Err(e) => self.fail(e),
        }
    }
    fn fail(&mut self, e: impl std::fmt::Display) {
        self.err = true;
        self.msg = e.to_string()
    }
    fn job(&mut self, t: &str, f: impl FnOnce() -> Result<Done> + Send + 'static) {
        if self.pending.is_some() {
            return;
        }
        self.msg = t.to_string();
        self.err = false;
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(f());
        });
    }
    fn review(&mut self) {
        if self.pending.is_some() {
            return;
        }
        let job = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        self.progress = Some(job.clone());
        let p = self.p.clone();
        self.a = None;
        self.job(
            "Validating observations and computing balances",
            move || {
                let a = analyze_with_progress(&p, |rows| {
                    job.fetch_max(rows, std::sync::atomic::Ordering::Relaxed) != usize::MAX
                })?;
                Ok(Done::Open(
                    Box::new(p),
                    Some(Arc::new(a)),
                    "Analysis updated".into(),
                ))
            },
        )
    }
    fn save(&mut self, kind: &'static str) {
        let (p, a, d) = (self.p.clone(), self.a.clone(), self.folder.clone());
        self.job("Writing protected revision", move || {
            store::save(&d, &p, a, kind)?;
            Ok(Done::Saved(format!("Created {kind} revision")))
        })
    }
    fn open(&mut self, p: Project) {
        if self.dirty {
            self.confirm = Some(Some(p));
            return;
        }
        self.load(p)
    }
    fn load(&mut self, p: Project) {
        self.p = p;
        self.a = None;
        self.preview = None;
        self.page = 0;
        self.selected = 0;
        self.search.clear();
        self.dirty = false;
        self.tab = if self.p.sources.is_empty() { 7 } else { 0 };
        if self.tab == 0 {
            self.review()
        } else {
            self.msg = "Define a campaign before importing measurements".into()
        }
    }
    fn restore(&mut self, path: PathBuf) {
        self.job("Verifying stored sources", move || {
            Ok(Done::Open(
                Box::new(store::open(&path)?),
                None,
                "Opened revision".into(),
            ))
        })
    }
    fn receive(&mut self, ctx: &eg::Context) {
        let Some(rx) = &self.pending else { return };
        let r = match rx.try_recv() {
            Ok(x) => x,
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(60));
                return;
            }
            Err(_) => Err(anyhow::anyhow!(
                "Job interrupted. Previous snapshots remain available."
            )),
        };
        self.pending = None;
        self.progress = None;
        self.err = false;
        match r {
            Err(e) => self.fail(format!("{e:#}")),
            Ok(Done::Saved(s)) => {
                self.msg = s;
                self.dirty = false;
                self.refresh()
            }
            Ok(Done::Report(s)) => {
                self.msg = format!("Created {s}.pdf and .json");
                self.refresh()
            }
            Ok(Done::Open(p, a, s)) => {
                self.msg = s;
                if let Some(a) = a {
                    if self.msg == "Imported and saved revision" {
                        self.preview = None;
                        self.dirty = false;
                        self.page = 0;
                        self.refresh()
                    }
                    self.p = *p;
                    self.a = Some(a);
                    self.selected = self.selected.min(self.a.as_ref().unwrap().cases.len() - 1)
                } else {
                    self.open(*p)
                }
            }
            Ok(Done::Table(t)) => {
                self.preview = Some(t);
                self.tab = 1;
                self.msg = "Check field mapping before applying".into()
            }
            Ok(Done::Profile(curve)) => {
                self.p.config["curve"] = serde_json::json!(curve);
                self.invalidate();
                self.tab = 7;
                self.msg = "Verified embedded profile selected. Run analysis.".into();
            }
            Ok(Done::ProfileWritten(name)) => {
                self.msg = format!("Created {name}");
            }
            Ok(Done::Attachment(f)) => {
                if self.p.attachments.len() >= 64 {
                    self.fail("Attachment limit reached");
                    return;
                }
                self.p.attachments.push(f);
                self.dirty = true;
                self.msg = "Attached. Save a revision to retain the file.".into()
            }
        }
    }
    fn file(&mut self, attachment: bool) {
        let path = PathBuf::from(self.path.trim());
        self.job("Reading local file", move || {
            if attachment {
                return Ok(Done::Attachment(store::import(&path)?));
            }
            if path.extension().is_some_and(|x| x == "siqm") {
                return Ok(Done::Profile(registry::import(
                    &store::import(&path)?.bytes()?,
                )?));
            }
            if path.extension().is_some_and(|x| x == "siq") {
                return Ok(Done::Open(
                    Box::new(store::open(&path)?),
                    None,
                    "Imported revision".into(),
                ));
            }
            Ok(Done::Table(Table::read(store::import(&path)?)?))
        })
    }
    fn picker(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.path)
                    .desired_width(360.)
                    .hint_text("Drop a local file here or paste its absolute path"),
            );
            if primary(ui, "Open file") {
                self.file(false)
            }
            if ui.button("Attach only").clicked() {
                self.file(true)
            }
        });
    }
    fn invalidate(&mut self) {
        self.dirty = true;
        self.a = None;
        self.err = false;
        self.msg = "Edited inputs. Run analysis to refresh all results.".into()
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &eg::Context, _: &mut eframe::Frame) {
        self.receive(ctx);
        if ctx.input(|i| i.viewport().close_requested())
            && !self.quit
            && (self.dirty || self.pending.is_some())
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.confirm = Some(None);
        }
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.first().and_then(|x| x.path.clone())) {
            self.path = p.display().to_string();
            self.tab = 1;
        }
        let busy = self.pending.is_some();
        SidePanel::left("navigation")
            .exact_width(234.)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(INK)
                    .inner_margin(Margin::symmetric(14, 22)),
            )
            .show(ctx, |ui| {
                logo(ui);
                ui.add_space(30.);
                ui.label(
                    RichText::new("   WORKSPACE")
                        .size(11.)
                        .color(Color32::from_rgb(147, 176, 193))
                        .strong(),
                );
                ui.add_space(6.);
                for (i, &s) in NAV.iter().enumerate() {
                    if nav(ui, s, i, self.tab == i) {
                        self.tab = i;
                    }
                }
                ui.with_layout(Layout::bottom_up(Align::LEFT), |u| {
                    u.label(
                        RichText::new("   v0.4.2  /    Local session")
                            .size(13.)
                            .color(AQUA),
                    );
                    u.label(RichText::new("   Scientist review only").color(WHITE));
                });
            });
        TopBottomPanel::bottom("status")
            .frame(
                Frame::new()
                    .fill(WHITE)
                    .inner_margin(Margin::symmetric(24, 9)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if busy {
                        ui.spinner();
                        if let Some(job) = &self.progress {
                            let n = job.load(std::sync::atomic::Ordering::Relaxed);
                            if n == usize::MAX {
                                ui.label("Cancelling analysis");
                            } else {
                                ui.label(format!("{n} rows read"));
                                if ui.button("Cancel analysis").clicked() {
                                    job.store(usize::MAX, std::sync::atomic::Ordering::Relaxed);
                                }
                            }
                        } else if ui
                            .button("Stop waiting")
                            .on_hover_text(
                                "Discards the response. A write already underway can finish.",
                            )
                            .clicked()
                        {
                            self.pending = None;
                            self.msg = "Detached. Check the folder for completed writes.".into()
                        }
                    }
                    ui.add(
                        Label::new(RichText::new(&self.msg).size(14.).color(if self.err {
                            RED
                        } else {
                            SEA
                        }))
                        .truncate(),
                    )
                    .on_hover_text(&self.msg);
                });
            });
        CentralPanel::default().frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(28,20))).show(ctx,|ui|{
 ui.horizontal(|ui|{tag(ui,if self.p.synthetic{"SIMULATED"}else{"LOCAL DATA"},if self.p.synthetic{AMBER}else{SEA});
 ui.add(Label::new(small(format!("{}    /    {}",self.p.name,self.p.compound))).truncate());
 ui.with_layout(Layout::right_to_left(Align::Center),|ui|{ui.add_enabled_ui(!busy,|ui|{
 if primary(ui,"Run analysis"){self.review()}
 if ui.button(if self.dirty{"Save revision *"}else{"Save revision"}).clicked(){self.save("save")}
 });});});
 ui.add_space(10.);ui.label(RichText::new(NAV[self.tab]).size(28.).strong().color(INK));ui.label(small(SUB[self.tab]).size(15.));ui.add_space(10.);
 ScrollArea::vertical().id_salt(self.tab).auto_shrink([false,false]).show(ui,|u|{u.set_min_width(u.available_width()-2.);
 u.add_enabled_ui(!busy,|u|{
 let old=key(&self.p);
 let a=self.a.clone();
 match self.tab{0=>self.projects(u),1=>self.data(u),7=>self.settings(u),8=>self.studies(u,a.as_deref()),i=>if let Some(a)=a{
 match i{2=>self.curves(u,&a),3=>self.compare(u,&a),4=>self.balance(u,&a),5=>self.plan(u,&a),6=>self.reports(u,&a),_=>{}}
 }else{panel(u,|u|{title(u,"No current results");u.label("Check Settings and Experimental data, then run analysis. Previous results are hidden after edits.");if u.button("Review settings").clicked(){self.tab=7}})}}
 if key(&self.p)!=old{self.invalidate()}
 });});});
        if self.confirm.is_some() {
            Modal::new(Id::new("discard")).show(ctx, |u| {
                title(u, "Leave this session?");
                u.label("Unsaved changes will be lost. Writes underway can finish.");
                u.horizontal(|u| {
                    if u.button("Keep editing").clicked() {
                        self.confirm = None
                    } else if u.button("Discard and continue").clicked() {
                        if let Some(p) = self.confirm.take().unwrap() {
                            self.load(p)
                        } else {
                            self.quit = true;
                            ctx.send_viewport_cmd(ViewportCommand::Close)
                        }
                    }
                });
            });
        }
    }
}
pub fn launch(input: Option<Project>) -> Result<()> {
    let folder = store::library()?;
    let p = input.unwrap_or_else(Project::demo);
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1350., 875.])
            .with_min_inner_size([1050., 720.]),
        ..Default::default()
    };
    eframe::run_native(
        "SolventIQ Workbench",
        opts,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(Visuals::light());
            cc.egui_ctx.style_mut(|s| {
                s.spacing.item_spacing = vec2(9., 7.);
                s.spacing.button_padding = vec2(13., 7.);
                s.spacing.interact_size.y = 30.;
                s.visuals.override_text_color = Some(INK);
                s.visuals.hyperlink_color = SEA;
                s.visuals.selection.bg_fill = Color32::from_rgb(189, 232, 229);
                s.visuals.widgets.inactive.bg_fill = Color32::from_rgb(229, 237, 240);
                s.visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(230, 238, 242);
                s.visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(207, 231, 231);
                s.visuals.faint_bg_color = BG;
                s.visuals.extreme_bg_color = Color32::from_rgb(245, 248, 250);
                s.text_styles
                    .insert(TextStyle::Body, FontId::proportional(15.));
                s.text_styles
                    .insert(TextStyle::Button, FontId::proportional(14.));
            });
            let mut a = App {
                p,
                a: None,
                folder,
                tab: 0,
                selected: 0,
                list: vec![],
                msg: String::new(),
                path: String::new(),
                preview: None,
                pending: None,
                progress: None,
                page: 0,
                order: 0,
                desc: false,
                show_fit: [true; 2],
                show_local: true,
                dirty: false,
                confirm: None,
                quit: false,
                err: false,
                search: String::new(),
                zoom: 1.,
            };
            a.refresh();
            a.review();
            Ok(Box::new(a))
        }),
    )
    .map_err(|e| anyhow::anyhow!("Desktop startup failed: {e}"))
}
