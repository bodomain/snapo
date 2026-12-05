use super::{
    Aftermath, Dialog, Entry, Phase, TimerDetails, accent, card, clock_text,
    components::{self, APRICOT, Action, Icon, MINT, heading},
    format_minutes, hairline, ink, muted, subdued, surface, teal,
};
use chrono::{Datelike, Days, NaiveDate};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, Ui, pos2, vec2,
};
use std::time::Instant;

const WEEKDAYS: [&str; 7] = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"];

pub(super) struct RecentActivity {
    today: NaiveDate,
    minutes: [f64; 7],
    sessions_today: usize,
}

impl RecentActivity {
    pub(super) fn from_entries(entries: &[Entry], today: NaiveDate) -> Self {
        let dates: [String; 7] =
            std::array::from_fn(|i| (today - Days::new(6 - i as u64)).to_string());
        let mut recent = Self {
            today,
            minutes: [0.; 7],
            sessions_today: 0,
        };
        for session in entries.iter().filter_map(Entry::active) {
            if session.date >= dates[0]
                && session.date <= dates[6]
                && let Some(i) = dates.iter().position(|date| date == &session.date)
            {
                recent.minutes[i] += session.duration_minutes;
                recent.sessions_today += usize::from(i == 6);
            }
        }
        recent
    }

    pub(super) fn today_summary(&self) -> String {
        let count = self.sessions_today;
        let unit = if count == 1 { "Sitzung" } else { "Sitzungen" };
        format!(
            "Heute · {} · {count} {unit}",
            format_minutes(self.minutes[6])
        )
    }

    pub(super) fn show(&self, ui: &mut Ui) {
        // The last tile gives the chart more room than the two single figures.
        let total_width = ui.available_width();
        let gap = 9.;
        let first = ((total_width - 2. * gap) * 0.305).floor();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (width, icon, label, value, chart) in [
                (
                    first,
                    Icon::Clock,
                    "Fokuszeit heute",
                    format_minutes(self.minutes[6]),
                    false,
                ),
                (
                    first,
                    Icon::Layers,
                    "Sitzungen heute",
                    self.sessions_today.to_string(),
                    false,
                ),
                (
                    total_width - 2. * (first + gap),
                    Icon::Chart,
                    "Letzte 7 Tage",
                    format_minutes(self.minutes.iter().sum()),
                    true,
                ),
            ] {
                let (r, response) = ui.allocate_exact_size(vec2(width, 80.), Sense::hover());
                let p = ui.painter_at(r);
                p.rect(
                    r,
                    10,
                    surface(),
                    Stroke::new(1.0_f32, hairline()),
                    egui::StrokeKind::Inside,
                );
                icon.paint(&p, r.min + vec2(20., 21.), 15., subdued());
                p.text(
                    r.min + vec2(34., 21.),
                    Align2::LEFT_CENTER,
                    label,
                    FontId::proportional(12.),
                    subdued(),
                );
                let font = FontId::new(23., egui::FontFamily::Name("semibold".into()));
                let value_galley = p.layout_no_wrap(value.clone(), font, ink());
                let value_width = value_galley.size().x;
                let top = r.bottom() - 23. - value_galley.size().y / 2.;
                p.galley(pos2(r.left() + 13., top), value_galley, ink());
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::Label,
                        true,
                        format!("{label} · {value}"),
                    )
                });
                let chart_width = (width - value_width - 36.).min(width * 0.41).min(118.);
                if chart && chart_width >= 80. {
                    let bounds = Rect::from_min_size(
                        pos2(r.right() - chart_width - 12., r.top() + 14.),
                        vec2(chart_width, 51.),
                    );
                    self.week_chart(ui, bounds);
                }
            }
        });
    }

    fn week_chart(&self, ui: &mut Ui, rect: Rect) {
        let max = self.minutes.iter().copied().fold(1., f64::max);
        let step = rect.width() / 7.;
        let base = rect.bottom() - 12.;
        for (i, &minutes) in self.minutes.iter().enumerate() {
            let day = self.today - Days::new(6 - i as u64);
            let weekday = WEEKDAYS[day.weekday().num_days_from_monday() as usize];
            let x = rect.left() + step * (i as f32 + 0.5);
            let h = (minutes / max) as f32 * (rect.height() - 15.);
            let bar = Rect::from_min_max(
                pos2(x - step * 0.31, base - h.max(2.)),
                pos2(x + step * 0.31, base),
            );
            let color = if minutes <= 0. {
                hairline()
            } else if i == 6 {
                accent()
            } else {
                teal()
            };
            ui.painter().rect_filled(bar, 2, color);
            ui.painter().text(
                pos2(x, rect.bottom()),
                Align2::CENTER_BOTTOM,
                weekday,
                FontId::proportional(9.),
                subdued(),
            );
            ui.interact(
                Rect::from_min_size(pos2(x - step / 2., rect.top()), vec2(step, rect.height())),
                ui.id().with(("week", i)),
                Sense::hover(),
            )
            .on_hover_text(format!(
                "{weekday}, {} · {}",
                day.format("%d.%m."),
                format_minutes(minutes)
            ));
        }
    }
}

impl Aftermath {
    pub(super) fn timer_card(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let now = Instant::now();
        let short = ctx.content_rect().height() < 600.;
        card().inner_margin(0).show(ui, |ui| {
            let width = ui.available_width();
            let stacked = width < 470.;
            let corners = if stacked {
                CornerRadius {
                    nw: 12,
                    ne: 12,
                    ..Default::default()
                }
            } else {
                CornerRadius {
                    nw: 12,
                    sw: 12,
                    ..Default::default()
                }
            };
            let margin = if short {
                10
            } else if width < 660. {
                15
            } else {
                22
            };
            if stacked {
                let (rect, _) = ui.allocate_exact_size(
                    vec2(width, if short { 116. } else { 160. }),
                    Sense::hover(),
                );
                self.dial(ui, rect, corners, now);
                egui::Frame::new()
                    .inner_margin(margin)
                    .show(ui, |ui| self.timer_form(ui, ctx, now));
            } else {
                let left = (width * if short { 0.32 } else { 0.41 }).min(430.).round();
                let row = ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.;
                    ui.allocate_space(vec2(left, if short { 146. } else { 216. }));
                    ui.vertical(|ui| {
                        ui.set_width(width - left);
                        egui::Frame::new().inner_margin(margin).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.spacing_mut().item_spacing.x = 8.;
                            self.timer_form(ui, ctx, now);
                        });
                    });
                });
                let rect = Rect::from_min_size(
                    row.response.rect.min,
                    vec2(left, row.response.rect.height()),
                );
                self.dial(ui, rect, corners, now);
            }
            if self.run.is_none()
                && let Some(details) = self.timer_details
            {
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(margin, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.separator();
                        match details {
                            TimerDetails::Plan => self.timer_plan(ui),
                            TimerDetails::Command => self.timer_command(ui, now),
                        }
                    });
            }
        });
    }

    fn dial(&self, ui: &mut Ui, rect: Rect, corners: CornerRadius, now: Instant) {
        let (time, state, fraction, signal) = if let Some(run) = &self.run {
            let elapsed = run.clock.elapsed(now);
            let remaining = run.clock.remaining(now);
            let fraction = run.clock.target.map_or_else(
                || (elapsed.as_secs_f32() % 60.) / 60.,
                |target| elapsed.as_secs_f32() / target.as_secs_f32(),
            );
            let (state, color) = if self.save_failed {
                ("SPEICHERFEHLER", Color32::from_rgb(255, 169, 161))
            } else if run.clock.paused {
                ("PAUSIERT", CREAM_DIM)
            } else {
                match run.phase {
                    Phase::Work => ("FOKUSZEIT", APRICOT),
                    Phase::ShortBreak => ("KURZE PAUSE", MINT),
                    Phase::LongBreak => ("LANGE PAUSE", MINT),
                }
            };
            (
                clock_text(remaining.unwrap_or(elapsed), remaining.is_some()),
                state,
                fraction.clamp(0., 1.),
                color,
            )
        } else {
            let minutes = if self.preferences.plan.endless {
                0
            } else {
                self.preferences.plan.work
            };
            (format!("{minutes:02}:00"), "BEREIT", 0., APRICOT)
        };
        components::instrument(ui, rect, corners, &time, state, fraction, signal);
    }

    fn timer_form(&mut self, ui: &mut Ui, ctx: &egui::Context, now: Instant) {
        let short = ctx.content_rect().height() < 600.;
        ui.spacing_mut().item_spacing.y = if short { 3. } else { 6. };
        let title_size = if short { 18. } else { 24. };
        if let Some(run) = &self.run {
            ui.add(egui::Label::new(heading(&run.clock.session.activity, title_size)).truncate())
                .on_hover_text(&run.clock.session.activity);
            let cycle = if run.plan.endless {
                "Ohne Zeitlimit".into()
            } else {
                format!("Zyklus {} von {}", run.cycle, run.plan.cycles)
            };
            muted(ui, &format!("{}  ·  {cycle}", run.phase.label()));
            if !run.clock.session.comment.is_empty() {
                ui.add(
                    egui::Label::new(RichText::new(&run.clock.session.comment).color(subdued()))
                        .truncate(),
                )
                .on_hover_text(&run.clock.session.comment);
            }
            let paused = run.clock.paused;
            let is_break = run.phase != Phase::Work;
            ui.add_space(if short { 4. } else { 16. });
            ui.horizontal_wrapped(|ui| {
                if self.save_failed {
                    if Icon::Check
                        .button(ui, "Speichern wiederholen", Action::Primary)
                        .clicked()
                    {
                        let complete = self.run.as_ref().is_some_and(|r| r.clock.complete(now));
                        self.finish_action(complete, ctx, now, true);
                    }
                } else {
                    let (icon, label) = if paused {
                        (Icon::Play, "Fortsetzen")
                    } else {
                        (Icon::Pause, "Pausieren")
                    };
                    if icon
                        .button(ui, label, Action::Primary)
                        .on_hover_text("F2")
                        .clicked()
                        && let Some(run) = &mut self.run
                    {
                        run.clock.toggle_pause(now);
                    }
                    if ui
                        .button(if is_break {
                            "Timer beenden"
                        } else {
                            "Speichern & beenden"
                        })
                        .clicked()
                    {
                        self.finish_action(false, ctx, now, true);
                    }
                }
                if ui.button("Verwerfen").clicked() {
                    self.dialog = Some(Dialog::Discard);
                }
            });
            return;
        }

        ui.label(heading("Neue Sitzung", title_size));
        let plan = &self.preferences.plan;
        let summary = if plan.endless {
            "Ohne Zeitlimit".into()
        } else {
            let cycles = if plan.cycles == 1 {
                "1 Zyklus".to_owned()
            } else {
                format!("{} Zyklen", plan.cycles)
            };
            format!(
                "{} min Fokus  ·  {} min Pause  ·  {cycles}",
                plan.work, plan.short_break
            )
        };
        muted(ui, &summary);
        ui.add_space(if short { 0. } else { 5. });
        let mut submit = false;
        ui.columns(2, |cols| {
            submit |= timer_input(
                &mut cols[0],
                "Aktivität",
                "Was steht an?",
                &mut self.preferences.activity,
            );
            submit |= timer_input(
                &mut cols[1],
                "Notiz",
                "Optional",
                &mut self.preferences.comment,
            );
        });
        ui.add_space(if short { 0. } else { 4. });
        if Icon::Play
            .button(ui, "Fokus starten", Action::Primary)
            .clicked()
            || submit
        {
            self.start_timer(ctx, now);
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().button_padding = vec2(5., 3.);
            for (details, icon, label) in [
                (TimerDetails::Plan, Icon::Sliders, "Timer-Plan"),
                (TimerDetails::Command, Icon::Terminal, "Command-Line"),
            ] {
                let expanded = self.timer_details == Some(details);
                if icon.button(ui, label, Action::Toggle(expanded)).clicked() {
                    self.timer_details = (!expanded).then_some(details);
                }
            }
        });
    }
}

const CREAM_DIM: Color32 = Color32::from_rgb(218, 222, 193);

fn timer_input(ui: &mut Ui, label: &str, hint: &str, value: &mut String) -> bool {
    let caption = ui.label(heading(label, 12.).color(subdued()));
    let input = ui
        .add(
            egui::TextEdit::singleline(value)
                .hint_text(hint)
                .margin(egui::Margin::symmetric(8, 5))
                .desired_width(f32::INFINITY),
        )
        .labelled_by(caption.id);
    input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::{Revision, Session};

    #[test]
    fn recent_activity_uses_recorded_days_and_only_active_heads() {
        let today = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
        let entry = |day: &str, minutes, deleted| {
            let mut session = Session::now("Lesen", minutes, "");
            session.date = day.into();
            let head = Revision {
                session,
                deleted,
                revision_id: "a".into(),
                session_id: "s".into(),
                parents: vec![],
                device_id: "gerät".into(),
                created_at: String::new(),
                legacy_id: None,
            };
            Entry {
                session_id: "s".into(),
                heads: vec![head],
            }
        };
        let mut conflict = entry("2026-01-02", 90., false);
        conflict.heads.push(Revision {
            revision_id: "b".into(),
            ..conflict.heads[0].clone()
        });
        let entries = [
            entry("2025-12-26", 10., false),
            entry("2025-12-27", 20., false),
            entry("2026-01-02", 25., false),
            entry("2026-01-02", 15., false),
            entry("2026-01-02", 60., true),
            entry("2026-01-03", 10., false),
            conflict,
        ];
        let recent = RecentActivity::from_entries(&entries, today);
        assert_eq!(recent.minutes, [20., 0., 0., 0., 0., 0., 40.]);
        assert_eq!(recent.sessions_today, 2);
    }
}
