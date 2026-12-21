use super::*;
use study::{ResultSet, Study};

impl App {
    pub(super) fn studies(&mut self, u: &mut Ui, a: Option<&Analysis>) {
        let mut s = self.p.study.clone();
        let initial = s.clone();
        let mut confirm = false;
        panel(u, |u| {
            u.horizontal_wrapped(|u| {
                title(u, "Measured binary profile");
                tag(
                    u,
                    &format!("Hot endpoint   {} K", self.p.config["hot_k"]),
                    SEA,
                );
                if self.p.synthetic && s.empty() && u.button("Load synthetic example").clicked() {
                    s = Study::demo();
                }
                if !s.empty() && u.button("Clear study").clicked() {
                    s = Study::default();
                }
            });
            u.horizontal_wrapped(|u| {
                field(u, "A ID", &mut s.a, 52.);
                field(u, "B ID", &mut s.b, 52.);
                u.label(small("Fraction of A, solvent only"));
                for b in ["mole", "mass"] {
                    u.selectable_value(&mut s.basis, b.to_owned(), b);
                }
                field(u, "Source", &mut s.source, 240.);
            });
            u.label(small("Enter z, x or z, x, lower, upper per line. Include pure B at 0, pure A at 1 and at least one interior reading. x is solute mole fraction."));
            u.add(
                TextEdit::multiline(&mut s.values)
                    .font(TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
                    .desired_rows(4)
                    .char_limit(65536)
                    .hint_text("Paste comma-separated measurements without a header"),
            );
        });
        panel(u, |u| {
            title(u, "Ideal fusion reference");
            u.horizontal_wrapped(|u| {
                field(u, "Melting K", &mut s.melting, 68.);
                field(u, "Heat J/mol", &mut s.heat, 84.);
                field(u, "ΔCp J/(mol K)", &mut s.cp, 64.);
                field(u, "Thermal record", &mut s.thermal_record, 270.);
            });
            u.label(small("Optional. Use liquid minus solid heat capacity. Enter 0 only for a deliberate constant-enthalpy sensitivity. No activity correction."));
        });
        if !s.empty() {
            let stamp = s.context(&self.p);
            let mut ok = s.confirmation.as_ref() == Some(&stamp);
            if !ok {
                s.confirmation = None;
            }
            u.horizontal_wrapped(|u| {
                if u.checkbox(
                    &mut ok,
                    "I verified the form, batch, units, phase and permissions for this study.",
                )
                .changed()
                {
                    s.confirmation = ok.then_some(stamp);
                }
                if u.add_enabled(ok && initial == s, Button::new("Calculate study"))
                    .clicked()
                {
                    confirm = true
                }
            });
        }
        let changed = s != initial;
        self.p.study = s;
        if confirm && !changed {
            self.review();
        }
        if !changed {
            if let Some(result) = a.and_then(|a| a.study.as_ref()) {
                panel(u, |u| {
                    if let Some([l, h]) = result.ideal {
                        u.horizontal_wrapped(|u| {
                            tag(u, "DERIVED", BLUE);
                            u.strong(format!("Ideal x     Cold {l:.6}    /    Hot {h:.6}"));
                            u.label(small("Single crystal reference only"));
                        });
                    }
                    if !result.knots.is_empty() {
                        plot(u, result, &self.p.study);
                    }
                });
            } else if !self.p.study.empty() {
                u.label(small("Review the inputs and confirm them before calculation. Results appear here and in both exports."));
            }
        }
    }
}
fn plot(u: &mut Ui, s: &ResultSet, input: &Study) {
    u.horizontal_wrapped(|u| {
        title(u, "Solute mole fraction");
        tag(u, "Input points", SEA);
        tag(u, "Log interpolation", BLUE);
        if s.knots[0].bounds.is_some() {
            tag(u, "Input bounds", MUTED);
        }
    });
    let (rect, r) = u.allocate_exact_size(vec2(u.available_width(), 132.), Sense::hover());
    let p = u.painter_at(rect);
    let area = Rect::from_min_max(rect.min + vec2(86., 10.), rect.max - vec2(18., 26.));
    let y = s
        .knots
        .iter()
        .map(|a| a.bounds.map_or(a.x, |b| b[1]))
        .fold(0., f64::max)
        * 1.08;
    let point = |z: f64, x: f64| {
        pos2(
            area.left() + area.width() * z as f32,
            area.bottom() - area.height() * (x / y) as f32,
        )
    };
    let axis = FontId::monospace(12.);
    for i in 0..=4 {
        let f = i as f64 / 4.;
        let l = point(0., f * y);
        p.line_segment([l, point(1., f * y)], Stroke::new(1.0_f32, LINE));
        p.text(
            l - vec2(8., 0.),
            Align2::RIGHT_CENTER,
            fmt(Some(f * y)),
            axis.clone(),
            MUTED,
        );
        p.text(
            point(f, 0.) + vec2(0., 6.),
            Align2::CENTER_TOP,
            format!("{f:.2}"),
            axis.clone(),
            MUTED,
        );
    }
    let mut curve = s.grid.iter().chain(&s.knots).collect::<Vec<_>>();
    curve.sort_by(|a, b| a.z.total_cmp(&b.z));
    for w in curve.windows(2) {
        let (l, h) = (w[0], w[1]);
        if let (Some(a), Some(b)) = (l.bounds, h.bounds) {
            p.add(Shape::convex_polygon(
                vec![
                    point(l.z, a[0]),
                    point(h.z, b[0]),
                    point(h.z, b[1]),
                    point(l.z, a[1]),
                ],
                Color32::from_rgb(214, 229, 243),
                Stroke::NONE,
            ));
        }
        p.line_segment(
            [point(l.z, l.x), point(h.z, h.x)],
            Stroke::new(2.5_f32, BLUE),
        );
    }
    for a in &s.knots {
        p.circle_filled(point(a.z, a.x), 4.6, SEA);
    }
    if let Some(pos) = r.hover_pos() {
        let i = (((pos.x - area.left()) / area.width()).clamp(0., 1.) * 100.).round() as usize;
        let x = &s.grid[i];
        p.line_segment([point(x.z, 0.), point(x.z, y)], Stroke::new(1.0_f32, MUTED));
        p.circle_filled(point(x.z, x.x), 4., INK);
        r.on_hover_text(format!("{}   z {:.2}   x {:.7}", x.class, x.z, x.x));
    }
    u.label(small(format!("{} fraction of {} in {} + {}. Bounds propagate the supplied limits only. Model error and phase stability are unknown.",input.basis,input.a,input.a,input.b)));
}
