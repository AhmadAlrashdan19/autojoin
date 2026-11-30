use chromiumoxide::Page;
use chromiumoxide::cdp::browser_protocol::network::{CookieParam, GetCookiesParams, TimeSinceEpoch};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::event::Reporter;

pub async fn persist_msal_key(page: &Page, rep: &Reporter) {
    let query = GetCookiesParams {
        urls: Some(vec![
            "https://teams.microsoft.com/".into(),
            "https://teams.cloud.microsoft/".into(),
            "https://login.microsoftonline.com/".into(),
        ]),
    };

    let Ok(response) = page.execute(query).await else {
        return;
    };

    let exp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs_f64()
        + 90.0 * 86400.0;

    let params: Vec<CookieParam> = response
        .result
        .cookies
        .iter()
        .filter(|c| c.name == "msal.cache.encryption")
        .filter_map(|c| {
            let mut b = CookieParam::builder()
                .name(&c.name)
                .value(&c.value)
                .domain(&c.domain)
                .path(&c.path)
                .secure(c.secure)
                .http_only(c.http_only)
                .expires(TimeSinceEpoch::new(exp));
            if let Some(s) = &c.same_site {
                b = b.same_site(s.clone());
            }
            b.build().ok()
        })
        .collect();

    let total = response.result.cookies.len();
    let matched = response
        .result
        .cookies
        .iter()
        .filter(|c| c.name == "msal.cache.encryption")
        .count();
    rep.log(format!(
        "persist_msal_key: total={total} matched={matched} built={}",
        params.len()
    ));

    if !params.is_empty() {
        let _ = page.set_cookies(params).await;
    }
}