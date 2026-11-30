use tokio::sync::mpsc;

#[derive(Debug, Clone)]
pub enum Event {
    Log(String),
    LoginWaiting,
    Joined { meeting: String, stay_minutes: u64 },
    Failed(String),
    ManualJoin { stay_minutes: u64 },
    Finished,
}

pub type EventRx = mpsc::UnboundedReceiver<Event>;

#[derive(Clone)]
pub struct Reporter(mpsc::UnboundedSender<Event>);

impl Reporter {
    pub fn emit(&self, event: Event) {
        let _ = self.0.send(event);
    }

    pub fn log(&self, msg: impl Into<String>) {
        self.emit(Event::Log(msg.into()));
    }
}

pub fn channel() -> (Reporter, EventRx) {
    let (tx, rx) = mpsc::unbounded_channel();
    (Reporter(tx), rx)
}