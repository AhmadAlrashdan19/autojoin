pub fn show(ui: &mut egui::Ui, status: &str, log: &[String]) {
    ui.label(status);
    ui.add_space(6.0);

    egui::Frame::new()
        .fill(ui.visuals().extreme_bg_color)
        .corner_radius(8)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for line in log {
                        ui.monospace(line);
                    }
                });
        });
}