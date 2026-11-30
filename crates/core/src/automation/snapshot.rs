use std::fs;

use chromiumoxide::Page;
use chromiumoxide::page::ScreenshotParams;

use crate::config::paths;
use crate::event::Reporter;

pub async fn snapshot(page: &Page, tag: &str, rep: &Reporter) {
    let js = r#"JSON.stringify({
        url: location.href,
        buttons: [...document.querySelectorAll('button,[role=button],a')]
            .map(x => (x.innerText || x.getAttribute('aria-label') || '').trim())
            .filter(Boolean).slice(0, 25),
        inputs: [...document.querySelectorAll('input')]
            .map(x => x.type + ':' + (x.placeholder || x.name || ''))
    })"#;
    match page.evaluate(js).await {
        Ok(v) => rep.log(format!("[{tag}] {}", v.into_value::<String>().unwrap_or_default())),
        Err(e) => rep.log(format!("[{tag}] evaluate failed: {e}")),
    }
}

pub async fn screenshot(page: &Page, tag: &str, rep: &Reporter) {
    let dir = paths::screenshot_dir();
    if let Err(e) = fs::create_dir_all(&dir) {
        rep.log(format!("[{tag}] cannot create {}: {e}", dir.display()));
        return;
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
    }

    let path = dir.join(format!("autojoin-{}.png", tag.replace(' ', "-")));
    let params = ScreenshotParams::builder().full_page(true).build();
    match page.save_screenshot(params, &path).await {
        Ok(_) => rep.log(format!("[{tag}] screenshot saved in: {}", path.display())),
        Err(e) => rep.log(format!("[{tag}] screenshot failed: {e}")),
    }
}