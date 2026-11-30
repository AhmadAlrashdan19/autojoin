use anyhow::{Result, anyhow};
use chromiumoxide::{Browser, BrowserConfig};
use futures::StreamExt;
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

use super::msal::persist_msal_key;
use super::teams;
use super::website::has_button;
use crate::config::{Config, browser::resolve_browser, paths};
use crate::event::{Event, Reporter};
use crate::platform::alarm::alarm_start;

async fn launch(browser_name: &str) -> Result<Browser> {
    let browser_path = resolve_browser(browser_name)?;

    let browser_cfg = BrowserConfig::builder()
        .chrome_executable(&browser_path)
        .user_data_dir(paths::profile_dir(browser_name)?)
        .with_head()
        .window_size(1280, 800)
        .viewport(None)
        .args([
            "--lang=en-US",
            "--password-store=basic",
            "--deny-permission-prompts",
        ])
        .build()
        .map_err(|e| anyhow!(e))?;

    let (browser, mut handler) = Browser::launch(browser_cfg).await?;
    tokio::spawn(async move {
        while let Some(_event) = handler.next().await {
            // ignore non-fatal errors, keep loop alive
        }
    });
    Ok(browser)
}

/// Open the home page so the user can sign in. Returns after `done` fires
/// (or its sender is dropped).
pub async fn login(
    cfg: &Config,
    browser_arg: Option<&str>,
    rep: &Reporter,
    done: oneshot::Receiver<()>,
) -> Result<()> {
    let settings = &cfg.settings;
    let browser_name = browser_arg.unwrap_or(settings.browser.as_str());
    let mut browser = launch(browser_name).await?;

    let page = browser.new_page(settings.home_url.as_str()).await?;
    rep.emit(Event::LoginWaiting);
    let _ = done.await;
    persist_msal_key(&page, rep).await;
    browser.close().await?;
    browser.wait().await?;
    Ok(())
}

pub async fn run_meeting(
    cfg: &Config,
    selector: Option<&str>,
    browser_arg: Option<&str>,
    rep: &Reporter,
) -> Result<()> {
    let settings = &cfg.settings;
    let meeting = cfg.pick(selector)?;
    let browser_name = browser_arg.unwrap_or(settings.browser.as_str());
    let mut browser = launch(browser_name).await?;

    let page = browser.new_page("about:blank").await?;
    if let Err(e) = teams::run(&page, settings, meeting, rep).await {
        rep.emit(Event::Failed(format!("{e:#}")));
        persist_msal_key(&page, rep).await;
        let alarm = alarm_start(&format!("Auto-join failed: {e}. Join manually NOW!"));

        // Wait for the browser to be closed. If the user joins by hand: silence
        // the alarm and keep the browser open for the stay time.
        let stay = meeting.stay_minutes.unwrap_or(settings.stay_minutes);
        let mut deadline = Instant::now() + Duration::from_secs(600);
        let mut manual = false;
        while Instant::now() < deadline {
            if tokio::time::timeout(Duration::from_secs(2), browser.wait())
                .await
                .is_ok()
            {
                break; // browser closed by the user
            }
            if !manual && has_button(&page, "Leave|Hang up", false).await {
                manual = true;
                alarm.stop();
                rep.emit(Event::ManualJoin { stay_minutes: stay });
                deadline = Instant::now() + Duration::from_secs(stay * 60);
            }
        }
        alarm.stop();
    }

    persist_msal_key(&page, rep).await;
    let _ = browser.close().await;
    let _ = browser.wait().await;
    rep.emit(Event::Finished);

    Ok(())
}