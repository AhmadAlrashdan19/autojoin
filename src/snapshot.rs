use std::{env, fs};
use std::os::unix::fs::PermissionsExt;

use chromiumoxide::page::ScreenshotParams;
use chromiumoxide::Page;

pub async fn snapshot(page: &Page, tag: &str) {
    let js = r#"JSON.stringify({
        url: location.href,
        buttons: [...document.querySelectorAll('button,[role=button],a')]
            .map(x => (x.innerText || x.getAttribute('aria-label') || '').trim())
            .filter(Boolean).slice(0, 25),
        inputs: [...document.querySelectorAll('input')]
            .map(x => x.type + ':' + (x.placeholder || x.name || ''))
    })"#;
    match page.evaluate(js).await {
        Ok(v) => eprintln!("[{tag}] {}", v.into_value::<String>().unwrap_or_default()),
        Err(e) => eprintln!("[{tag}] evaluate failed: {e}"),
    }
}

pub async fn screenshot(page: &Page, tag: &str) {
    let base = env::var_os("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    
    let screenshot_dir = base.join("autojoin-screenshots");
    if let Err(e) = fs::create_dir_all(&screenshot_dir) {
        eprintln!("[{tag}] cannot create {screenshot_dir:?}: {e}");
        return;
    }

    let _ = fs::set_permissions(&screenshot_dir, fs::Permissions::from_mode(0o700));

    let path = screenshot_dir.join(format!("autojoin-{}.png", tag.replace(' ', "-")));
    let params = ScreenshotParams::builder().full_page(true).build();
    match page.save_screenshot(params, &path).await {
        Ok(_) => eprintln!("[{tag}] screenshot saved in: {}", path.display()),
        Err(e) => eprintln!("[{tag}] screenshot failed: {e}"),
    }
}
