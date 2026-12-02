use autojoin_core::config::Config;
use autojoin_core::event::Event;
use egui::Color32;

use crate::views::{Tab, meetings, settings, status};
use crate::worker::{self, Command, Worker};

pub struct App {
    tab: Tab,
    meetings: meetings::State,
    settings: settings::State,
    worker: Worker,
    config: Result<Config, String>,
    log: Vec<String>,
    status: String,
    running: bool,
    awaiting_login: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = Config::load().map_err(|e| format!("{e:#}"));
        let mut settings = settings::State::default();
        if let Ok(c) = &config { settings.load(&c.settings); }
        
        Self {
            worker: worker::spawn(cc.egui_ctx.clone()),
            config: Config::load().map_err(|e| format!("{e:#}")),
            log: Vec::new(),
            status: "Idle".into(),
            running: false,
            awaiting_login: false,
            tab: Tab::Status,
            meetings: Default::default(),
            settings,
        }
    }

    fn reload(&mut self) {
        self.config = Config::load().map_err(|e| format!("{e:#}"));
        if let Ok(c) = &self.config { self.settings.load(&c.settings); }
    }

    fn apply(&mut self, ev: Event) {
        match ev {
            Event::Log(m) => self.log.push(m),
            Event::LoginWaiting => {
                self.awaiting_login = true;
                self.status = "Sign in in the browser, then press Done".into();
            }
            Event::Joined { meeting, stay_minutes } => {
                self.status = format!("Joined {meeting}, staying {stay_minutes} min");
            }
            Event::Failed(m) => {
                self.status = format!("Failed: {m}");
                self.log.push(format!("ERROR: {m}"));
            }
            Event::ManualJoin { stay_minutes } => {
                self.status = format!("Manual join, browser open {stay_minutes} min");
            }
            Event::Finished => {
                self.running = false;
                self.awaiting_login = false;
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(ev) = self.worker.rx.try_recv() {
            self.apply(ev);
        }

        let frame = egui::Frame::new()
            .fill(ctx.style().visuals.panel_fill)
            .inner_margin(egui::Margin::symmetric(10, 10));

        let mut to_send: Option<Command> = None;

        egui::TopBottomPanel::top("tabs").frame(frame).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.tab, Tab::Status,
                    egui::RichText::new("Status").color(Color32::WHITE));
                ui.selectable_value(&mut self.tab, Tab::Meetings,
                    egui::RichText::new("Meetings").color(Color32::WHITE));
                ui.selectable_value(&mut self.tab, Tab::Settings,
                    egui::RichText::new("Settings").color(Color32::WHITE));

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.running && ui.button("Stop").clicked() {
                        to_send = Some(Command::Stop);
                    }
                    if self.awaiting_login && ui.button("Done").clicked() {
                        to_send = Some(Command::LoginDone);
                    }
                    if ui.add_enabled(!self.running, egui::Button::new("Login")).clicked() {
                        to_send = Some(Command::Login);
                    }
                });
            });
        });

        let mut reload = false;
        let mut go_status = false;
        
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| match self.tab {
            Tab::Status => status::show(ui, &self.status, &self.log),
            Tab::Settings => reload = settings::show(ui, &mut self.settings),
            Tab::Meetings => match &self.config {
                Ok(cfg) => match meetings::show(ui, &mut self.meetings, cfg, self.running) {
                    meetings::Action::Run(name) => {
                        to_send = Some(Command::Run(name));
                        go_status = true;
                    }
                    meetings::Action::Reload => reload = true,
                    meetings::Action::None => {}
                }
                Err(e) => { ui.colored_label(egui::Color32::RED, e); }
            }
        });

        if reload { self.reload(); }
        if go_status { self.tab = Tab::Status }

        if let Some(cmd) = to_send {
            if matches!(cmd, Command::Run(_) | Command::Login) {
                self.running = true;
                self.status = "Starting...".into();
                self.tab = Tab::Status;
            }
            let _ = self.worker.tx.send(cmd);
        }
    }
}