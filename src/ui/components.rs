use super::{accent, background, hairline, ink, palette, subdued, surface, tint};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, Response,
    RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};

pub(super) const FOREST: Color32 = Color32::from_rgb(25, 49, 42);
pub(super) const CREAM: Color32 = Color32::from_rgb(250, 248, 236);
pub(super) const APRICOT: Color32 = Color32::from_rgb(255, 170, 111);
pub(super) const MINT: Color32 = Color32::from_rgb(152, 223, 186);

pub(super) fn heading(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text)
        .font(FontId::new(size, FontFamily::Name("semibold".into())))
        .color(ink())
}

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Timer,
    Chart,
    Trash,
    Branch,
    Settings,
    Calendar,
    Clock,
    Layers,
    List,
    Search,
    Filter,
    Sliders,
    Terminal,
    Play,
    Pause,
    Download,
    Plus,
    Check,
    Monitor,
    Cloud,
}

impl Icon {
    pub(super) fn paint(self, painter: &Painter, center: Pos2, size: f32, color: Color32) {
        let u = size / 24.0;
        let p = |x: f32, y: f32| center + vec2((x - 12.0) * u, (y - 12.0) * u);
        let stroke = Stroke::new(1.7 * u, color);
        let path = |points: &[(f32, f32)]| {
            painter.add(egui::Shape::line(
                points.iter().map(|&(x, y)| p(x, y)).collect(),
                stroke,
            ));
        };
        let circle = |x, y, r| {
            painter.circle_stroke(p(x, y), r * u, stroke);
        };
        let box_at = |x, y, w, h, r| {
            painter.rect_stroke(
                Rect::from_min_size(p(x, y), vec2(w * u, h * u)),
                r,
                stroke,
                StrokeKind::Middle,
            );
        };
        match self {
            Self::Timer => {
                circle(12., 14., 8.);
                path(&[(9., 2.), (15., 2.)]);
                path(&[(12., 2.), (12., 5.)]);
                path(&[(12., 14.), (15.5, 10.)]);
            }
            Self::Chart => {
                path(&[(3., 3.), (3., 20.), (22., 20.)]);
                for (x, y) in [(7., 13.), (12., 8.), (17., 4.)] {
                    path(&[(x, y), (x, 16.)]);
                }
            }
            Self::Trash => {
                path(&[(3., 6.), (21., 6.)]);
                path(&[(9., 5.), (9.5, 3.), (14.5, 3.), (15., 5.)]);
                path(&[(5.5, 7.), (6.5, 20.), (17.5, 20.), (18.5, 7.)]);
                path(&[(10., 10.), (10.5, 17.)]);
                path(&[(14., 10.), (13.5, 17.)]);
            }
            Self::Branch => {
                circle(7., 4.5, 2.2);
                circle(7., 19.5, 2.2);
                circle(18., 7., 2.2);
                path(&[(7., 7.), (7., 17.)]);
                path(&[(18., 9.2), (17., 12.), (14., 14.), (7., 15.)]);
            }
            Self::Settings => {
                let points = (0..32)
                    .map(|i| {
                        let r = if matches!(i % 4, 1 | 2) { 9.5 } else { 7.5 };
                        center + Vec2::angled(i as f32 * std::f32::consts::TAU / 32.0) * r * u
                    })
                    .collect();
                painter.add(egui::Shape::closed_line(points, stroke));
                circle(12., 12., 3.);
            }
            Self::Calendar => {
                box_at(3.5, 5.5, 17., 15., 2.);
                path(&[(4., 10.), (20., 10.)]);
                path(&[(8., 3.), (8., 8.)]);
                path(&[(16., 3.), (16., 8.)]);
            }
            Self::Clock => {
                circle(12., 12., 9.);
                path(&[(12., 6.5), (12., 12.), (16., 14.)]);
            }
            Self::Layers => {
                path(&[(3., 8.), (12., 3.), (21., 8.), (12., 13.), (3., 8.)]);
                path(&[(3., 12.), (12., 17.), (21., 12.)]);
                path(&[(3., 16.), (12., 21.), (21., 16.)]);
            }
            Self::List => {
                for y in [6., 12., 18.] {
                    path(&[(8., y), (21., y)]);
                    painter.circle_filled(p(3., y), 1.2 * u, color);
                }
            }
            Self::Search => {
                circle(10., 10., 6.5);
                path(&[(15., 15.), (21., 21.)]);
            }
            Self::Filter => {
                for (y, l, r) in [(6., 3., 21.), (12., 6., 18.), (18., 9., 15.)] {
                    path(&[(l, y), (r, y)]);
                }
            }
            Self::Sliders => {
                for (y, x) in [(6., 8.), (12., 16.), (18., 10.)] {
                    path(&[(3., y), (x - 2., y)]);
                    circle(x, y, 2.);
                    path(&[(x + 2., y), (21., y)]);
                }
            }
            Self::Terminal => {
                path(&[(4., 6.), (10., 12.), (4., 18.)]);
                path(&[(12., 18.), (20., 18.)]);
            }
            Self::Play => {
                painter.add(egui::Shape::convex_polygon(
                    vec![p(6., 3.), p(20., 12.), p(6., 21.)],
                    color,
                    Stroke::NONE,
                ));
            }
            Self::Pause => {
                for x in [7., 15.] {
                    painter.rect_filled(
                        Rect::from_min_size(p(x, 4.), vec2(3. * u, 16. * u)),
                        1,
                        color,
                    );
                }
            }
            Self::Download => {
                path(&[(12., 3.), (12., 14.)]);
                path(&[(7., 10.), (12., 15.), (17., 10.)]);
                path(&[(4., 15.), (4., 20.), (20., 20.), (20., 15.)]);
            }
            Self::Plus => {
                path(&[(4., 12.), (20., 12.)]);
                path(&[(12., 4.), (12., 20.)]);
            }
            Self::Check => path(&[(3., 12.), (9., 18.), (21., 5.)]),
            Self::Monitor => {
                box_at(3., 4., 18., 13., 2.);
                path(&[(12., 17.), (12., 20.)]);
                path(&[(8., 21.), (16., 21.)]);
            }
            Self::Cloud => path(&[
                (6., 18.),
                (3., 17.),
                (2., 14.),
                (3., 11.),
                (6., 10.),
                (7., 7.),
                (10., 5.),
                (14., 5.),
                (17., 7.),
                (18., 10.),
                (21., 11.),
                (22., 14.),
                (21., 17.),
                (18., 18.),
                (6., 18.),
            ]),
        }
    }

    pub(super) fn button(self, ui: &mut Ui, label: &str, kind: Action) -> Response {
        let id = ui.next_auto_id().with("icon");
        let color = match kind {
            Action::Primary if palette().dark => FOREST,
            Action::Primary => Color32::WHITE,
            Action::Toggle(true) => accent(),
            _ => ink(),
        };
        let icon = egui::Atom::custom(id, Vec2::splat(15.0));
        let mut button = egui::Button::new((icon, heading(label, 13.0).color(color)));
        button = match kind {
            Action::Primary => button.fill(accent()).min_size(vec2(0., 35.)),
            Action::Toggle(on) => button.selected(on).frame_when_inactive(on),
            Action::Secondary => button,
        };
        let drawn = button.atom_ui(ui);
        if let Some(rect) = drawn.rect(id) {
            self.paint(ui.painter(), rect.center(), 15., color);
        }
        if drawn.response.has_focus() {
            ui.painter().rect_stroke(
                drawn.response.rect.expand(2.),
                8,
                Stroke::new(1.5_f32, accent()),
                StrokeKind::Outside,
            );
        }
        drawn
            .response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

pub(super) enum Action {
    Primary,
    Secondary,
    Toggle(bool),
}

pub(super) fn brand(ui: &mut Ui, expanded: bool) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.), Sense::hover());
    let c = if expanded {
        pos2(row.left() + 19., row.center().y)
    } else {
        row.center()
    };
    let painter = ui.painter();
    painter.rect_filled(Rect::from_center_size(c, Vec2::splat(35.)), 10, FOREST);
    painter.circle_stroke(c, 10.5, Stroke::new(1.8_f32, CREAM));
    painter.line_segment([c - vec2(0., 6.), c], Stroke::new(2.0_f32, APRICOT));
    painter.line_segment([c, c + vec2(5., 3.)], Stroke::new(2.0_f32, APRICOT));
    painter.circle_filled(c, 1.8, APRICOT);
    if expanded {
        painter.text(
            pos2(c.x + 26., c.y),
            Align2::LEFT_CENTER,
            "Aftermath",
            FontId::new(22., FontFamily::Name("semibold".into())),
            ink(),
        );
    }
}

pub(super) fn nav_item(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    selected: bool,
    expanded: bool,
) -> Response {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 39.), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label)
    });
    let painter = ui.painter();
    if selected {
        painter.rect_filled(r, 8, if palette().dark { tint() } else { FOREST });
    } else if response.hovered() {
        painter.rect_filled(r, 8, background());
    }
    if response.has_focus() {
        painter.rect_stroke(
            r.shrink(1.),
            8,
            Stroke::new(2.0_f32, accent()),
            StrokeKind::Inside,
        );
    }
    let c = pos2(
        if expanded {
            r.left() + 20.
        } else {
            r.center().x
        },
        r.center().y,
    );
    icon.paint(painter, c, 19., if selected { APRICOT } else { subdued() });
    if expanded {
        painter.text(
            pos2(c.x + 19., c.y),
            Align2::LEFT_CENTER,
            label,
            FontId::new(14., FontFamily::Name("semibold".into())),
            if selected { CREAM } else { ink() },
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(label)
}

pub(super) fn empty_state(ui: &mut Ui, icon: Icon, title: &str, detail: &str) {
    let compact = ui.ctx().content_rect().height() < 600.;
    ui.add_space(if compact { 2. } else { 8. });
    egui::Frame::new()
        .fill(background())
        .corner_radius(8)
        .inner_margin(if compact { 9 } else { 15 })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(
                    Vec2::splat(if compact { 32. } else { 40. }),
                    Sense::hover(),
                );
                ui.painter().rect_filled(r, 10, surface());
                ui.painter().rect_stroke(
                    r,
                    10,
                    Stroke::new(1.0_f32, hairline()),
                    StrokeKind::Inside,
                );
                icon.paint(ui.painter(), r.center(), 19., subdued());
                ui.add_space(3.);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.;
                    ui.label(heading(title, 14.));
                    if !detail.is_empty() {
                        ui.label(RichText::new(detail).size(12.).color(subdued()));
                    }
                });
            });
        });
}

/// A graduated face. The marker uses the elapsed fraction of a timed phase or
/// the actual seconds hand of an open-ended session.
pub(super) fn instrument(
    ui: &mut Ui,
    rect: Rect,
    corners: CornerRadius,
    time: &str,
    state: &str,
    fraction: f32,
    signal: Color32,
) {
    let response = ui.interact(rect, ui.id().with("focus-instrument"), Sense::hover());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Label, true, format!("{state} · {time}"))
    });
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter_at(rect);
    p.rect_filled(rect, corners, FOREST);
    let c = rect.center();
    let radius = (rect.height().min(rect.width()) * 0.422).min(111.);
    let contour = Color32::from_rgb(55, 80, 65);
    // Clip the fine contours away from the rounded outer corners.
    let pattern = p.with_clip_rect(rect.shrink(4.));
    for band in -9..=9 {
        let points = (0..=48)
            .map(|i| {
                let x = i as f32 / 48.;
                let offset = band as f32 * 0.086;
                let y = 0.80 - 0.48 * x
                    + offset
                    + 0.13 * (x * 7.4 + offset * 1.8).sin()
                    + 0.055 * (x * 15. + offset * 2.2).sin();
                rect.min + vec2(rect.width() * x, rect.height() * y)
            })
            .collect();
        pattern.add(egui::Shape::line(points, Stroke::new(0.7_f32, contour)));
    }
    let face = Color32::from_rgb(28, 54, 46);
    p.circle_filled(c, radius + 3., FOREST);
    p.circle(
        c,
        radius,
        face,
        Stroke::new(1.0_f32, Color32::from_rgb(94, 117, 96)),
    );
    p.circle_stroke(
        c,
        radius * 0.79,
        Stroke::new(0.8_f32, Color32::from_rgb(65, 91, 75)),
    );
    for tick in 0..60 {
        let direction = Vec2::angled((tick as f32 / 60. - 0.25) * std::f32::consts::TAU);
        let major = tick % 5 == 0;
        let length = if major { 0.11 } else { 0.05 };
        let color = if tick as f32 / 60. < fraction || tick == 0 {
            signal
        } else if major {
            Color32::from_rgb(183, 198, 174)
        } else {
            Color32::from_rgb(96, 123, 101)
        };
        p.line_segment(
            [
                c + direction * radius * (0.95 - length),
                c + direction * radius * 0.95,
            ],
            Stroke::new(if major { 2.0_f32 } else { 1.0 }, color),
        );
    }
    let point = |t: f32| c + Vec2::angled((t - 0.25) * std::f32::consts::TAU) * radius;
    if fraction > 0.0 {
        let segments = (fraction * 100.).ceil() as usize;
        let points = (0..=segments)
            .map(|i| point(fraction * i as f32 / segments as f32))
            .collect();
        p.add(egui::Shape::line(points, Stroke::new(2.4_f32, signal)));
    }
    p.circle_filled(point(fraction), radius * 0.031 + 0.9, signal);
    p.text(
        c - vec2(0., radius * 0.36),
        Align2::CENTER_CENTER,
        state,
        FontId::new(
            (radius * 0.12).clamp(9., 13.),
            FontFamily::Name("semibold".into()),
        ),
        signal,
    );
    let size = (radius * 0.48).min(radius * 2.35 / time.len() as f32);
    p.text(
        c,
        Align2::CENTER_CENTER,
        time,
        FontId::monospace(size),
        CREAM,
    );
    p.text(
        c + vec2(0., radius * 0.36),
        Align2::CENTER_CENTER,
        "MIN / SEK",
        FontId::monospace((radius * 0.095).clamp(8., 10.)),
        Color32::from_rgb(174, 194, 172),
    );
}
