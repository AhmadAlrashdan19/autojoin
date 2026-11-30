use anyhow::{Result, anyhow};
use autojoin_core::automation::session;
use autojoin_core::config::{Config, file_create};
use autojoin_core::event::{self, Event, EventRx};
use autojoin_core::platform::alarm::alarm;
use tokio::sync::oneshot;

fn arg_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

fn spawn_printer(mut rx: EventRx) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        while let Some(ev) = rx.recv().await {
            match ev {
                Event::Log(m) => eprintln!("{m}"),
                Event::LoginWaiting => {
                    eprintln!("Sign in fully (including MFA), then press Enter here...")
                }
                Event::Joined { meeting, stay_minutes } => {
                    println!("joined {meeting}, staying {stay_minutes} minutes")
                }
                Event::Failed(m) => eprintln!("ERROR: {m}"),
                Event::ManualJoin { stay_minutes } => eprintln!(
                    "Manual join detected, alarm stopped. Browser stays open {stay_minutes} min."
                ),
                Event::Finished => {}
            }
        }
    })
}

async fn real_main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let set_default = args.iter().any(|a| a == "--set-as-default");
    let login_only = args.iter().any(|a| a == "--login");
    let selector = arg_value(&args, "--meeting");
    let browser_arg = arg_value(&args, "--browser");

    let cfg = Config::load()?;

    if set_default {
        let browser_name = browser_arg.ok_or_else(|| {
            anyhow!(r#"Error: "--browser <name>" is required with --set-as-default"#)
        })?;
        Config::set_browser_as_default(browser_name)?;
        println!("Setting default browser successfully => browser: {browser_name}");
        return Ok(());
    }

    let (rep, rx) = event::channel();
    let printer = spawn_printer(rx);

    let result = if login_only {
        let (tx, done) = oneshot::channel();
        tokio::task::spawn_blocking(move || {
            let mut s = String::new();
            let _ = std::io::stdin().read_line(&mut s);
            let _ = tx.send(());
        });
        session::login(&cfg, browser_arg, &rep, done).await
    } else {
        session::run_meeting(&cfg, selector, browser_arg, &rep).await
    };

    drop(rep); // closes the channel so the printer flushes and ends
    let _ = printer.await;
    result
}

#[tokio::main]
async fn main() {
    match file_create::create_config_file() {
        Ok(Some(path)) => println!("{} created successfully.", path.display()),
        Ok(None) => {}
        Err(e) => eprintln!("config setup: {e:#}"),
    }

    if let Err(e) = real_main().await {
        eprintln!("FATAL: {e:#?}");
        alarm(&format!("autojoin failed to start: {e}")).await;
        std::process::exit(1);
    }
}