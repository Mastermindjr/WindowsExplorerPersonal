
use super::*;

impl App {
    /// Вікно журналу збоїв (0.44.4): після збою — запис минулого запуску, з меню — увесь журнал.
    pub(super) fn crash_ui(&mut self, ctx: &egui::Context) {
        let Some((text, fresh)) = &self.crash_report else { return };
        let (text, fresh) = (text.clone(), *fresh);
        let t = crate::i18n::t;
        let mut open = true;
        let mut close = false;
        let title = if fresh { t("«Тека» минулого разу закрилася через помилку") } else { t("Журнал збоїв") };
        let entries = crate::crashlog::entries(&text);
        // (0.46.8) сталої ширини, кожен збій — окрема картка з кнопкою «Повідомити на GitHub»;
        // раніше — суцільний текст на 760 пікс., вікно розтягувалося
        egui::Window::new(title).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0)).open(&mut open).show(ctx, |ui| {
            ui.set_width(560.0);
            if entries.is_empty() {
                ui.label(RichText::new(t("Збоїв не було.")).color(dim()));
            } else {
                let h = (ctx.content_rect().height() * 0.6).clamp(160.0, 520.0);
                egui::ScrollArea::vertical().max_height(h).auto_shrink([false, true]).show(ui, |ui| {
                    for (i, e) in entries.iter().enumerate() {
                        let c = crate::crashlog::Card::from(e);
                        egui::Frame::group(ui.style()).inner_margin(8).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.allocate_ui_with_layout(vec2(ui.available_width(), 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                ui.add(Label::new(RichText::new(&c.what).strong()).truncate());
                            });
                            let mut sub = c.when.clone();
                            if !c.version.is_empty() {
                                sub = format!("{sub} · {}", c.version);
                            }
                            if let Some(n) = &c.note {
                                sub = format!("{sub} · {n}");
                            }
                            ui.label(RichText::new(sub).small().color(dim()));
                            if !c.details.is_empty() {
                                egui::CollapsingHeader::new(RichText::new(t("Подробиці")).small()).id_salt(("crash-card", i, fresh)).show(ui, |ui| {
                                    ui.add(Label::new(RichText::new(&c.details).monospace().small()).wrap());
                                });
                            }
                        });
                        ui.add_space(4.0);
                    }
                });
            }
            ui.add_space(6.0);
            ui.allocate_ui_with_layout(vec2(ui.available_width(), 28.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                if !entries.is_empty() && ui.button(t("Копіювати весь журнал")).clicked() {
                    ctx.copy_text(text.clone());
                    self.status(t("Звіт скопійовано"));
                }
                if ui.button(t("Відкрити теку журналу")).clicked() {
                    let _ = std::process::Command::new("explorer").arg(crate::config::data_dir()).spawn();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(t("Закрити")).clicked() {
                        close = true;
                    }
                });
            });
        });
        if !open || close {
            self.crash_report = None;
        }
    }

}
