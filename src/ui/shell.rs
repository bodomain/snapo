use super::{
    Aftermath, Page, clock_text,
    components::{Action, Icon, brand, heading, nav_item},
    danger, hairline, ink, muted, subdued, surface, teal,
};
use chrono::{Datelike, Local};
use eframe::egui::{self, Align, Layout, RichText, Sense, Stroke, Ui, Vec2, vec2};
use std::time::Instant;

impl Page {
    fn icon(self) -> Icon {
        match self {
            Self::Focus => Icon::Timer,
            Self::Stats => Icon::Chart,
            Self::Trash => Icon::Trash,
            Self::Conflicts => Icon::Branch,
            Self::Settings => Icon::Settings,
        }
    }
}

impl Aftermath {
    pub(super) fn navigation(&mut self, ctx: &egui::Context) {
        let expanded = ctx.content_rect().width() >= 930.;
        let margin = if expanded { 14 } else { 8 };
        egui::SidePanel::left("workspace-navigation")
            .exact_width(if expanded { 184. } else { 58. })
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(surface())
                    .inner_margin(egui::Margin::symmetric(margin, 17)),
            )
            .show(ctx, |ui| {
                ui.painter().vline(
                    ui.max_rect().right() + margin as f32 - 0.5,
                    ui.max_rect().top() - 17. ..=ui.max_rect().bottom() + 17.,
                    Stroke::new(1.0_f32, hairline()),
                );
                brand(ui, expanded);
                ui.add_space(if expanded { 26. } else { 16. });
                self.nav_page(ui, Page::Focus, expanded);
                self.nav_page(ui, Page::Stats, expanded);
                ui.add_space(7.);
                ui.separator();
                ui.add_space(7.);
                self.nav_page(ui, Page::Trash, expanded);
                self.nav_page(ui, Page::Conflicts, expanded);

                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    if self.remote.is_none() && self.syncing.is_none() {
                        let (r, response) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 27.), Sense::hover());
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Label, true, "Nur lokal")
                        });
                        let c = if expanded {
                            r.left_center() + vec2(16., 0.)
                        } else {
                            r.center()
                        };
                        Icon::Monitor.paint(ui.painter(), c, 16., teal());
                        if expanded {
                            ui.painter().text(
                                c + vec2(17., 0.),
                                egui::Align2::LEFT_CENTER,
                                "Nur lokal",
                                egui::FontId::proportional(12.),
                                subdued(),
                            );
                        }
                        response.on_hover_text("Sitzungen werden auf diesem Gerät gespeichert.");
                        ui.separator();
                        ui.add_space(2.);
                    }
                    self.nav_page(ui, Page::Settings, expanded);
                });
            });
    }

    fn nav_page(&mut self, ui: &mut Ui, page: Page, expanded: bool) {
        let count = if page == Page::Conflicts {
            self.entries.iter().filter(|e| e.conflicted()).count()
        } else {
            0
        };
        let label = if count > 0 {
            format!("Konflikte ({count})")
        } else {
            page.title().to_string()
        };
        let response = nav_item(ui, page.icon(), &label, self.page == page, expanded);
        if !expanded && count > 0 {
            ui.painter()
                .circle_filled(response.rect.right_top() + vec2(-7., 7.), 3.5, danger());
        }
        if response.clicked() && self.page != page {
            self.page = page;
            self.selected = None;
        }
    }

    pub(super) fn page_header(&mut self, ui: &mut Ui) {
        let short = ui.ctx().content_rect().height() < 600.;
        ui.horizontal(|ui| {
            ui.label(
                heading(self.page.title(), if short { 24. } else { 31. })
                    .extra_letter_spacing(-0.9),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.page != Page::Focus
                    && let Some(run) = &self.run
                {
                    let now = Instant::now();
                    let remaining = run.clock.remaining(now);
                    let time = clock_text(
                        remaining.unwrap_or_else(|| run.clock.elapsed(now)),
                        remaining.is_some(),
                    );
                    let status = if self.save_failed {
                        "Speicherfehler"
                    } else if run.clock.paused {
                        "Pausiert"
                    } else {
                        run.phase.label()
                    };
                    if Icon::Timer
                        .button(ui, &format!("{status} · {time}"), Action::Secondary)
                        .on_hover_text("Zum Timer")
                        .clicked()
                    {
                        self.page = Page::Focus;
                        self.selected = None;
                    }
                } else if ui.available_width() > 162. {
                    let date = Local::now().date_naive();
                    let weekday = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"]
                        [date.weekday().num_days_from_monday() as usize];
                    let month = [
                        "Januar",
                        "Februar",
                        "März",
                        "April",
                        "Mai",
                        "Juni",
                        "Juli",
                        "August",
                        "September",
                        "Oktober",
                        "November",
                        "Dezember",
                    ][date.month0() as usize];
                    ui.label(
                        RichText::new(format!(
                            "{weekday}, {}. {month} {}",
                            date.day(),
                            date.year()
                        ))
                        .size(12.)
                        .color(subdued()),
                    );
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(15.), Sense::hover());
                    Icon::Calendar.paint(ui.painter(), r.center(), 15., subdued());
                }
            });
        });
        let subtitle = self.page.subtitle();
        if !subtitle.is_empty() {
            muted(ui, subtitle);
        }
        ui.add_space(if short { 3. } else { 10. });
    }

    pub(super) fn sync_footer(&mut self, ctx: &egui::Context) {
        if self.remote.is_none() && self.syncing.is_none() && self.sync_error.is_none() {
            return;
        }
        egui::TopBottomPanel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(surface())
                    .inner_margin(egui::Margin::symmetric(14, 5)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let (status, color) = if self.syncing.is_some() {
                        ui.spinner();
                        ("Synchronisierung läuft …", ink())
                    } else if self.sync_error.is_some() {
                        ("Synchronisierung fehlgeschlagen", danger())
                    } else {
                        ("Cloud-Synchronisierung aktiv", teal())
                    };
                    ui.colored_label(color, status);
                    if self.remote.is_some() {
                        muted(ui, &format!("{} Revisionen ausstehend", self.pending));
                        muted(
                            ui,
                            &format!(
                                "Zuletzt: {}",
                                self.last_success
                                    .as_deref()
                                    .map(super::short_timestamp)
                                    .unwrap_or_else(|| "noch nie".into())
                            ),
                        );
                        if ui
                            .add_enabled(
                                self.syncing.is_none(),
                                egui::Button::new("Jetzt synchronisieren"),
                            )
                            .clicked()
                        {
                            self.start_sync(ctx);
                        }
                    }
                    if self.sync_error.is_some() && ui.small_button("Details").clicked() {
                        self.page = Page::Settings;
                        self.selected = None;
                    }
                });
            });
    }
}
