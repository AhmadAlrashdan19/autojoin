use autojoin_core::config::{Config, settings::Settings};
use egui::{Margin, TextEdit};

#[derive(Default)]
pub struct State {
    home_url: String,
    email: String,
    browser: String,
    stay: u64,
    msg: Option<(bool, String)>, // (success?, text)
}

impl State {
    pub fn load(&mut self, stg: &Settings) {
        self.home_url = stg.home_url.clone();
        self.email = stg.email.clone();
        self.browser = stg.browser.clone();
        self.stay = stg.stay_minutes;
    }
}

fn field(ui: &mut egui::Ui, text: &mut String) {
    ui.add(
        TextEdit::singleline(text)
            .margin(Margin::symmetric(10, 8))
            .desired_width(280.0),
    );
}

pub fn show(ui: &mut egui::Ui, state: &mut State) -> bool {
    egui::Frame::group(ui.style())
        .corner_radius(8.0)
        .inner_margin(10.0)
        .show(ui, |ui| {
            egui::Grid::new("Settings").num_columns(2).show(ui, |ui| {
                ui.label("Home URL");
                field(ui, &mut state.home_url);
                ui.end_row();
                ui.label("Email");
                field(ui, &mut state.email);
                ui.end_row();
                ui.label("Browser");
                field(ui, &mut state.browser);
                ui.end_row();
                ui.label("Default stay (min)");
                ui.add(egui::DragValue::new(&mut state.stay).range(1..=600));
                ui.end_row();
            });
        });

    let mut saved = false;
    if ui.button("Save").clicked() {
        let stg = Settings {
            home_url: state.home_url.trim().into(),
            email: state.email.trim().into(),
            browser: state.browser.trim().into(),
            stay_minutes: state.stay,
        };
        match Config::save_settings(&stg) {
            Ok(()) => {
                state.msg = Some((true, "Saved".into()));
                saved = true;
            }
            Err(e) => state.msg = Some((false, format!("{e:#}"))),
        }
    }

    if let Some((ok, text)) = &state.msg {
        let color = if *ok { egui::Color32::GREEN } else { egui::Color32::RED };
        ui.colored_label(color, text);
    }

    saved
}
