pub mod meetings;
pub mod settings;
pub mod status;

#[derive(PartialEq, Clone, Copy)]
pub enum Tab {
    Status,
    Meetings,
    Settings,
}