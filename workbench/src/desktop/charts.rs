use super::*;
fn line(p: &Painter, a: Pos2, b: Pos2, w: f32, c: Color32) {
    p.line_segment([a, b], Stroke::new(w, c));
}
pub fn logo(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(198., 44.), Sense::hover());
    let p = ui.painter();
    let z = r.left_center() + vec2(21., 0.);
    for i in 0..6 {
        let v = |k: i32| z + Vec2::angled((k as f32 + 0.5) * std::f32::consts::PI / 3.) * 17.;
        line(p, v(i), v(i + 1), 2.3, AQUA);
        if i % 2 == 0 {
            p.circle_filled(v(i), 3., WHITE);
        }
    }
    line(p, z - vec2(7., 0.), z + vec2(7., 0.), 3., AQUA);
    p.text(
        z + vec2(32., -8.),
        Align2::LEFT_CENTER,
        "SolventIQ",
        FontId::proportional(23.),
        WHITE,
    );
    p.text(
        z + vec2(33., 13.),
        Align2::LEFT_CENTER,
        "W O R K B E N C H",
        FontId::proportional(11.),
        AQUA,
    );
}
pub fn nav(ui: &mut Ui, s: &str, i: usize, active: bool) -> bool {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.), Sense::click());
    let p = ui.painter();
    if active || response.hovered() {
        p.rect_filled(
            r,
            7,
            if active {
                Color32::from_rgb(27, 83, 94)
            } else {
                Color32::from_rgb(40, 68, 86)
            },
        );
    }
    let c = if active {
        AQUA
    } else {
        Color32::from_rgb(196, 213, 226)
    };
    let z = r.left_center() + vec2(19., 0.);
    let sections: &[(i32, i32)] = match i {
        0 => &[
            (-8, 6),
            (-8, -6),
            (-2, -6),
            (0, -3),
            (8, -3),
            (8, 6),
            (-8, 6),
        ],
        1 => &[
            (-7, 7),
            (-7, -7),
            (7, -7),
            (7, 7),
            (-7, 7),
            (-7, -2),
            (7, -2),
            (7, 2),
            (-7, 2),
        ],
        2 => &[
            (-7, -7),
            (-7, 7),
            (8, 7),
            (8, 6),
            (-7, 6),
            (-7, 3),
            (-3, 0),
            (1, 1),
            (7, -6),
        ],
        3 => &[
            (-6, 6),
            (-6, 0),
            (-6, 6),
            (0, 6),
            (0, -7),
            (0, 6),
            (6, 6),
            (6, -3),
        ],
        4 => &[(-8, 0), (-4, -7), (4, -7), (8, 0), (0, 8), (-8, 0), (8, 0)],
        5 => &[(-6, 0), (-1, 5), (7, -5)],
        6 => &[
            (-6, 8),
            (-6, -8),
            (2, -8),
            (6, -4),
            (6, 8),
            (-6, 8),
            (-6, 2),
            (3, 2),
        ],
        8 => &[(-8, 6), (-5, 0), (0, -6), (4, -2), (8, 6)],
        _ => &[(-8, -4), (8, -4), (8, -3), (-8, -3), (-8, 4), (8, 4)],
    };
    for pair in sections.windows(2) {
        let v = |(a, b): (i32, i32)| z + vec2(a as f32, b as f32);
        line(p, v(pair[0]), v(pair[1]), 1.5, c)
    }
    if i == 7 {
        for n in [-3., 3.] {
            p.circle_filled(z + vec2(n, n), 3., c);
        }
    }
    p.text(
        z + vec2(21., 0.),
        Align2::LEFT_CENTER,
        s,
        FontId::proportional(15.),
        if active { WHITE } else { c },
    );
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
pub fn stats(ui: &mut Ui, data: &[(&str, String, Color32)]) {
    let width = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(width, 84.), Sense::hover());
    let step = (width + 12.) / data.len() as f32;
    for (i, (label, value, c)) in data.iter().enumerate() {
        let start = r.min + vec2(step * i as f32, 0.);
        let p = ui.painter();
        p.rect_filled(Rect::from_min_size(start, vec2(step - 12., 83.)), 9, WHITE);
        p.rect_filled(
            Rect::from_min_size(start + vec2(0., 14.), vec2(3., 55.)),
            2,
            *c,
        );
        p.text(
            start + vec2(18., 14.),
            Align2::LEFT_TOP,
            label,
            FontId::proportional(14.),
            MUTED,
        );
        p.text(
            start + vec2(17., 35.),
            Align2::LEFT_TOP,
            value,
            FontId::proportional(24.),
            *c,
        );
    }
    ui.add_space(6.);
}
struct Axes {
    r: Rect,
    lo: f64,
    hi: f64,
    max: f64,
}
impl Axes {
    fn map(&self, x: f64, y: f64) -> Pos2 {
        pos2(
            self.r.left() + self.r.width() * ((x - self.lo) / (self.hi - self.lo)) as f32,
            self.r.bottom() - self.r.height() * (y / self.max) as f32,
        )
    }
    fn draw(ui: &mut Ui, lo: f64, hi: f64, max: f64, x: &str, y: &str, h: f32) -> (Self, Response) {
        let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
        let a = Self {
            r: Rect::from_min_max(r.min + vec2(82., 34.), r.max - vec2(60., 49.)),
            lo,
            hi,
            max,
        };
        let p = ui.painter();
        p.text(r.min, Align2::LEFT_TOP, y, FontId::proportional(13.), MUTED);
        p.text(
            r.center_bottom(),
            Align2::CENTER_BOTTOM,
            x,
            FontId::proportional(13.),
            MUTED,
        );
        for i in 0..=5 {
            let frac = i as f64 / 5.;
            let x = lo + frac * (hi - lo);
            let y = max * frac;
            let pt = a.map(x, y);
            line(p, a.map(lo, y), a.map(hi, y), 1., LINE);
            p.text(
                pos2(a.r.left() - 13., pt.y),
                Align2::RIGHT_CENTER,
                fmt(Some(y)),
                FontId::monospace(12.),
                MUTED,
            );
            p.text(
                pos2(pt.x, a.r.bottom() + 13.),
                Align2::CENTER_CENTER,
                format!("{x:.2}"),
                FontId::monospace(12.),
                MUTED,
            );
        }
        (a, res)
    }
}
pub fn curve(ui: &mut Ui, c: &Case, a: &Analysis, local: bool, fits: [bool; 2]) {
    if c.points.len() < 2 {
        ui.label("At least two distinct admissible temperatures are required.");
        return;
    }
    let lo = c.points[0][0];
    let hi = c.points.last().unwrap()[0];
    let max = c
        .rows
        .iter()
        .map(|&i| {
            let r = &a.rows[i];
            r.x.unwrap() + r.u.unwrap_or_default()
        })
        .chain(
            c.fits
                .iter()
                .flat_map(|f| [f.at(lo).unwrap(), f.at(hi).unwrap()]),
        )
        .fold(0., f64::max);
    let (ax, res) = Axes::draw(
        ui,
        lo,
        hi,
        max * 1.1,
        "Temperature  /  K",
        "Solute mole fraction  /  x",
        296.,
    );
    let p = ui.painter();
    for f in &c.fits {
        if !fits[usize::from(f.inverse)] {
            continue;
        }
        let xy = |i: usize| {
            let t = lo + (hi - lo) * i as f64 / 120.;
            ax.map(t, f.at(t).unwrap())
        };
        for i in 0..120 {
            if !f.inverse || i % 3 != 0 {
                line(
                    p,
                    xy(i),
                    xy(i + 1),
                    2.,
                    if f.inverse { AMBER } else { BLUE },
                )
            }
        }
    }
    if local {
        let model = registry::Curve::load(&a.core["configuration"]).expect("validated model");
        for w in c.points.windows(2) {
            let xy = |i: usize| {
                let a = i as f64 / 24.;
                let t = w[0][0] + a * (w[1][0] - w[0][0]);
                ax.map(t, segment(w[0][1], w[1][1], model.fraction(a, w[1][0], t)))
            };
            for j in 0..24 {
                line(p, xy(j), xy(j + 1), 2.4, SEA)
            }
        }
    }
    for &i in &c.rows {
        let v = &a.rows[i];
        let t = v.k.unwrap();
        let x = v.x.unwrap();
        if let Some(u) = v.u {
            let top = ax.map(t, u + x);
            let bottom = ax.map(t, (x - u).max(0.));
            line(p, top, bottom, 1.5, INK);
            for z in [top, bottom] {
                line(p, z - vec2(5., 0.), z + vec2(5., 0.), 1.5, INK)
            }
        }
        p.circle(ax.map(t, x), 5., WHITE, Stroke::new(2.5_f32, INK));
    }
    if let Some(z) = res.hover_pos() {
        let q = c
            .points
            .iter()
            .min_by(|a, b| {
                (ax.map(a[0], a[1]).x - z.x)
                    .abs()
                    .total_cmp(&(ax.map(b[0], b[1]).x - z.x).abs())
            })
            .unwrap();
        let h = ax.map(q[0], q[1]);
        line(p, h, ax.map(q[0], 0.), 1., MUTED);
        p.circle_filled(h, 5., SEA);
        res.on_hover_text(format!("{:.4} K    x = {:.8}", q[0], q[1]));
    }
}
pub fn frontier(ui: &mut Ui, a: &Analysis) {
    let mut v: Vec<_> = a
        .cases
        .iter()
        .filter_map(|c| Some((c, c.base()?.gross?, 100. * c.base()?.recovery)))
        .collect();
    if v.is_empty() {
        ui.label("No supported positive crystal balance.");
        return;
    }
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    let (ax, _) = Axes::draw(
        ui,
        0.,
        v.last().unwrap().1 * 1.1,
        100.,
        "Gross solvent  /  kg per kg crystal",
        "Equilibrium recovery  /  %",
        234.,
    );
    let p = ui.painter();
    let mut prev = None;
    for (c, x, y) in v {
        let z = ax.map(x, y);
        let color = if c.pareto {
            SEA
        } else if c.base().unwrap().within {
            BLUE
        } else {
            AMBER
        };
        if c.pareto {
            if let Some(b) = prev {
                line(p, b, z, 1.4, SEA)
            }
            prev = Some(z);
        }
        p.circle_filled(z, 5., color);
        p.text(
            z + vec2(9., -8.),
            Align2::LEFT_CENTER,
            &c.id,
            FontId::proportional(14.),
            color,
        );
    }
}
