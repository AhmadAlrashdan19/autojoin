use anyhow::Result;
use autojoin_core::automation::session;
use autojoin_core::config::Config;
use autojoin_core::event::{self, Event, Reporter};
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

pub enum Command {
    Run(String),
    Login,
    LoginDone,
    Stop,
}

pub struct Worker {
    pub tx: mpsc::UnboundedSender<Command>,
    pub rx: mpsc::UnboundedReceiver<Event>,
}

async fn run_job(name: String, rep: Reporter) -> Result<()> {
    let cfg = Config::load()?;
    session::run_meeting(&cfg, Some(&name), None, &rep).await
}

async fn login_job(done: oneshot::Receiver<()>, rep: Reporter) -> Result<()> {
    let cfg = Config::load()?;
    session::login(&cfg, None, &rep, done).await
}

fn busy(job: &Option<JoinHandle<()>>) -> bool {
    job.as_ref().is_some_and(|j| !j.is_finished())
}

pub fn spawn(ctx: egui::Context) -> Worker {
    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<Command>();
    let (ui_tx, ui_rx) = mpsc::unbounded_channel::<Event>();

    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
        rt.block_on(async move {
            let (rep, mut ev_rx) = event::channel();

            // core events -> UI, waking egui each time
            tokio::spawn(async move {
                while let Some(ev) = ev_rx.recv().await {
                    let _ = ui_tx.send(ev);
                    ctx.request_repaint();
                }
            });

            let mut job: Option<JoinHandle<()>> = None;
            let mut login_done: Option<oneshot::Sender<()>> = None;

            while let Some(cmd) = cmd_rx.recv().await {
                match cmd {
                    Command::Run(name) => {
                        if busy(&job) {
                            continue;
                        }
                        let rep = rep.clone();
                        job = Some(tokio::spawn(async move {
                            if let Err(e) = run_job(name, rep.clone()).await {
                                rep.emit(Event::Failed(format!("{e:#}")));
                            }
                            rep.emit(Event::Finished);
                        }));
                    }
                    Command::Login => {
                        if busy(&job) {
                            continue;
                        }
                        let (tx, rx) = oneshot::channel();
                        login_done = Some(tx);
                        let rep = rep.clone();
                        job = Some(tokio::spawn(async move {
                            if let Err(e) = login_job(rx, rep.clone()).await {
                                rep.emit(Event::Failed(format!("{e:#}")));
                            }
                            rep.emit(Event::Finished);
                        }));
                    }
                    Command::LoginDone => {
                        if let Some(tx) = login_done.take() {
                            let _ = tx.send(());
                        }
                    }
                    Command::Stop => {
                        if let Some(j) = job.take() {
                            j.abort();
                        }
                        rep.emit(Event::Finished);
                    }
                }
            }
        });
    });

    Worker { tx: cmd_tx, rx: ui_rx }
}