use anyhow::{Result, bail};
use autojoin_core::config::{Config, meeting::Meeting};

const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

pub enum Action {
    None,
    Run(String),
    Reload, // Reread Config if the file changed
}

#[derive(Default)]
struct Form {
    original: Option<String>, // The previous name when updating
    name: String,
    link: String,
    time: String,
    stay: String, // empty = use the default
    days: [bool; 7],
}

impl Form {
    fn from_meeting(m: &Meeting) -> Self {
        let mut days = [false; 7];
        for (i, d) in DAYS.iter().enumerate() {
            days[i] = m.days.iter().any(|c| c.eq_ignore_ascii_case(d));
        }

        Self {
            original: Some(m.name.clone()),
            name: m.name.clone(),
            link: m.link.clone(),
            time: m.time.clone(),
            stay: m.stay_minutes.map(|s| s.to_string()).unwrap_or_default(),
            days,
        }
    }

    fn to_meeting(&self) -> Result<Meeting> {
        let days: Vec<String> = DAYS
            .iter()
            .zip(self.days)
            .filter(|(_, on)| *on)
            .map(|(d, _)| d.to_string())
            .collect();

        if days.is_empty() {
            bail!("Pick at least one day");
        }

        let stay_minutes = match self.stay.trim() {
            "" => None,
            s => Some(s.parse::<u64>()?),
        };

        Ok(Meeting {
            name: self.name.trim().into(),
            link: self.link.trim().into(),
            days,
            time: self.time.trim().into(),
            stay_minutes
        })
    }

    fn save(&self) -> Result<()> {
        let m = self.to_meeting()?;
        Config::upsert_meeting(&m)?;
        
        // Name changed: Delete the old name after the save success
        if let Some(old) = &self.original {
            if !old.eq_ignore_ascii_case(&m.name) {
                Config::remove_meeting(old)?;
            }
        }

        Ok(())
    }
}

#[derive(Default)]
pub struct State {
    form: Option<Form>,
    error: Option<String>,
}

pub fn show(
    ui: &mut egui::Ui,
    state: &mut State,
    cfg: &Config,
    running: bool
) -> Action {
    let mut action = Action::None;
    
    for m in cfg.meetings() {
        egui::Frame::group(ui.style())
            .corner_radius(8.0)
            .inner_margin(10)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.strong(&m.name.to_uppercase());
                    ui.label(format!("{} {}", m.days.join(","), m.time));
                    if ui.add_enabled(!running, egui::Button::new("Run")).clicked() {
                        action = Action::Run(m.name.clone());
                    }
                    if ui.button("Edit").clicked() {
                        state.form = Some(Form::from_meeting(m));
                        state.error = None;
                    }
                    if ui.button("Delete").clicked() {
                        match Config::remove_meeting(&m.name) {
                            Ok(()) => action = Action::Reload,
                            Err(e) => state.error = Some(format!("{e:#}")),
                        }
                    }
                });
            });
        ui.add_space(6.0);
    }

    if ui.button("Add meeting").clicked() {
        state.form = Some(Form::default());
        state.error = None;
    }

    let mut close = false;
    if let Some(form) = &mut state.form {
        ui.separator();
        egui::Grid::new("meeting_form").num_columns(2).show(ui, |ui| {
            ui.label("Name");
            ui.text_edit_singleline(&mut form.name);
            ui.end_row();
            ui.label("Link");
            ui.text_edit_singleline(&mut form.link);
            ui.end_row();
            ui.label("Time (HH:MM)");
            ui.text_edit_singleline(&mut form.time);
            ui.end_row();
            ui.label("Stay (min, optional)");
            ui.text_edit_singleline(&mut form.stay);
            ui.end_row();
            ui.label("Days");
            ui.horizontal(|ui| {
                for (i, d) in DAYS.iter().enumerate() {
                    ui.checkbox(&mut form.days[i], *d);
                }
            });
            ui.end_row();
        });

        ui.horizontal(|ui| {
            if ui.button("Save").clicked() {
                match form.save() {
                    Ok(()) => {
                        close = true;
                        action = Action::Reload;
                    }
                    Err(e) => state.error = Some(format!("{e:#}")),
                }
            }
            if ui.button("Cancel").clicked() {
                close = true;
            }
        });
    }

    if close {
        state.form = None;
        state.error = None;
    }

    if let Some(e) = &state.error {
        ui.colored_label(egui::Color32::RED, e);
    }

    action
}
