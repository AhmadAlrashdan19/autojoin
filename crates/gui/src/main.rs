mod apps;
mod style;
mod views;
mod worker;

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "autojoin",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            crate::style::apply_style(&cc.egui_ctx);
            Ok(Box::new(apps::App::new(cc)))
        }),
    )
}