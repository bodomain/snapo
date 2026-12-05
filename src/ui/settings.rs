use super::{
    Aftermath, Dialog, Palette, SyncMode, Theme, accent, background, card,
    components::{Action, Icon, heading},
    danger, hairline, ink, muted, subdued, surface,
};
use eframe::egui::{
    self, Align2, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};

impl Aftermath {
    pub(super) fn settings(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_title(ui, Icon::Monitor, "Darstellung");
            ui.horizontal_wrapped(|ui| {
                for (theme, label) in [(Theme::Light, "Hell"), (Theme::Dark, "Dunkel")] {
                    if theme_option(ui, theme, label, self.preferences.theme == theme) {
                        self.preferences.theme = theme;
                    }
                }
            });
        });
        ui.add_space(10.);
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_title(ui, Icon::Layers, "Deine Daten");
            muted(
                ui,
                "Sitzungen werden zuerst in dieser lokalen Datenbank gespeichert.",
            );
            ui.add(
                egui::Label::new(
                    RichText::new(self.store.path.display().to_string())
                        .monospace()
                        .size(13.),
                )
                .wrap(),
            );
            ui.add_space(6.);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        self.syncing.is_none(),
                        egui::Button::new("Python-Datenbank importieren"),
                    )
                    .clicked()
                {
                    self.dialog = Some(Dialog::Import {
                        path: String::new(),
                        error: None,
                    });
                }
                if Icon::Download
                    .button(ui, "CSV exportieren", Action::Secondary)
                    .on_hover_text("Exportiert aktive Sitzungen nach den Verlaufsfiltern.")
                    .clicked()
                {
                    self.export_dialog();
                }
                if ui.button("Datenbank prüfen").clicked() {
                    match self.store.check() {
                        Ok(()) => self.notify("Datenbankprüfung erfolgreich.", false),
                        Err(error) => self.notify(error.to_string(), true),
                    }
                }
            });
        });
        ui.add_space(10.);
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_title(ui, Icon::Cloud, "Synchronisierung");
            match &self.configured {
                Ok(remote) => {
                    ui.label(&remote.url);
                    let enabled = self.remote.is_some();
                    let label = if enabled { "Cloud-Synchronisierung ausschalten" } else { "Cloud-Synchronisierung einschalten" };
                    if ui.add_enabled(self.syncing.is_none(), egui::Button::new(label)).clicked() {
                        if enabled {
                            self.remote = None;
                            self.sync_error = None;
                            self.sync_again = false;
                        } else {
                            self.remote = Some(remote.clone());
                            self.start_sync(ctx);
                        }
                    }
                    ui.add_space(6.);
                    muted(ui, "Synchronisieren");
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .selectable_label(
                                self.preferences.sync_mode == SyncMode::Interval,
                                "Nach jeder Änderung und alle 15 Sekunden",
                            )
                            .on_hover_text(
                                "Hält die Cloud fortlaufend auf dem neuesten Stand.",
                            )
                            .clicked()
                        {
                            self.preferences.sync_mode = SyncMode::Interval;
                        }
                        if ui
                            .selectable_label(
                                self.preferences.sync_mode == SyncMode::Events,
                                "Nur bei Ereignissen",
                            )
                            .on_hover_text(
                                "Abgleich nur zu Ereignissen: App-Start, Sitzungsstart, \
                                 Sitzungsende und jede eigene Änderung. Kein regelmäßiger \
                                 Hintergrundstakt.",
                            )
                            .clicked()
                        {
                            self.preferences.sync_mode = SyncMode::Events;
                        }
                    });
                }
                Err(message) => {
                    ui.label(message);
                    muted(ui,"Setze TURSO_DATABASE_URL und TURSO_AUTH_TOKEN in .env und starte die App neu. Mit --env-file kannst du eine andere Datei wählen.");
                }
            }
            if let Some(error) = &self.sync_error { ui.colored_label(danger(),error); }
            ui.collapsing("Verbindungsdetails", |ui| {
                match self.preferences.sync_mode {
                    SyncMode::Interval => muted(
                        ui,
                        "Bei aktiver Verbindung werden Sitzungen nach jeder Änderung und alle 15 Sekunden abgeglichen. Aktive Timer bleiben auf diesem Gerät.",
                    ),
                    SyncMode::Events => muted(
                        ui,
                        "Bei aktiver Verbindung wird nur bei Ereignissen abgeglichen: App-Start, Sitzungsstart, Sitzungsende und jede eigene Änderung. Aktive Timer bleiben auf diesem Gerät.",
                    ),
                }
                muted(ui, "Bei einem Verbindungsfehler bleiben Änderungen lokal gespeichert. Jeder Rechner braucht eine eigene Desktop-Datei. Python-Cloud-Datenbanken müssen Schema v2 verwenden.");
            });
        });
        ui.add_space(10.);
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_title(ui, Icon::Terminal, "Tastenkürzel");
            egui::Grid::new("shortcut-list").spacing([18.,5.]).show(ui,|ui| {
                for (keys, action) in [
                    ("F2", "Timer pausieren / fortsetzen"),
                    ("Strg+N", "Sitzung ergänzen"),
                    ("Strg+E", "Ausgewählte Sitzung bearbeiten"),
                    ("Strg+D", "In den Papierkorb verschieben"),
                    ("Strg+R", "Aus dem Papierkorb wiederherstellen"),
                    ("Strg+S", "Jetzt synchronisieren"),
                    ("F5", "Verlauf neu laden"),
                    ("Strg+Q", "App beenden"),
                    ("Escape", "Dialog abbrechen"),
                ] {
                    egui::Frame::new().fill(background()).stroke(Stroke::new(1.0_f32,hairline()))
                        .corner_radius(4).inner_margin(egui::Margin::symmetric(6,2)).show(ui,|ui| {
                            ui.label(RichText::new(keys).monospace().size(12.));
                        });
                    ui.label(action);
                    ui.end_row();
                }
            });
            ui.add_space(6.);
            muted(ui, "Timer-Einstellungen werden gespeichert. Ein Prozessabbruch beendet den laufenden Timer.");
        });
    }
}

fn section_title(ui: &mut Ui, icon: Icon, title: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(egui::Vec2::splat(21.), Sense::hover());
        icon.paint(ui.painter(), r.center(), 19., subdued());
        ui.label(heading(title, 20.));
    });
    ui.add_space(4.);
}

fn theme_option(ui: &mut Ui, theme: Theme, label: &str, active: bool) -> bool {
    let (r, response) = ui.allocate_exact_size(vec2(143., 51.), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, active, label)
    });
    let p = ui.painter();
    p.rect(
        r,
        8,
        if response.hovered() {
            background()
        } else {
            surface()
        },
        Stroke::new(
            if active || response.has_focus() {
                1.6_f32
            } else {
                1.0
            },
            if active || response.has_focus() {
                accent()
            } else {
                hairline()
            },
        ),
        StrokeKind::Inside,
    );
    let swatch = Palette::of(theme);
    let sample = Rect::from_min_size(r.left_center() + vec2(10., -14.), vec2(39., 28.));
    p.rect(
        sample,
        4,
        swatch.background,
        Stroke::new(1.0_f32, swatch.line),
        StrokeKind::Inside,
    );
    p.rect_filled(
        Rect::from_min_size(sample.min + vec2(4., 4.), vec2(7., 20.)),
        2,
        swatch.tint,
    );
    p.rect_filled(
        Rect::from_min_size(sample.min + vec2(14., 6.), vec2(18., 4.)),
        1,
        swatch.ink,
    );
    p.rect_filled(
        Rect::from_min_size(sample.min + vec2(14., 14.), vec2(14., 5.)),
        1,
        swatch.accent,
    );
    p.text(
        pos2(sample.right() + 9., r.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.),
        ink(),
    );
    if active {
        Icon::Check.paint(p, r.right_center() - vec2(13., 0.), 14., accent());
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}
