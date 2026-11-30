mod apps;
mod views;
mod worker;

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "autojoin",
        eframe::NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(apps::App::new(cc)))),
    )
}