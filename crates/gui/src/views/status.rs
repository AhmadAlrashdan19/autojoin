pub fn show(ui: &mut egui::Ui, status: &str, log: &[String]) {
    ui.label(status);
    ui.separator();
    egui::ScrollArea::vertical()
        .stick_to_bottom(true)
        .show(ui, |ui| {
            for line in log {
                ui.monospace(line);
            }
        });
}