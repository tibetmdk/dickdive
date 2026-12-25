//! Dealing with things that may not be there.

use anyhow::Result;
use serde_json::json;
use tokio::time::{Instant, sleep_until};

use crate::browser::BrowserLink;
use crate::senses::Microphone;

/// Waits forever when there is no such moment.
pub async fn until(moment: Option<Instant>) {
    match moment {
        Some(moment) => sleep_until(moment).await,
        None => std::future::pending().await,
    }
}

/// Waits forever without a microphone.
pub async fn listen(microphone: &mut Option<Microphone>) -> Result<Vec<u8>> {
    match microphone {
        Some(microphone) => microphone.listen().await,
        None => std::future::pending().await,
    }
}

/// The browser may not be there, so nothing waits for it.
pub fn tell(browser: &BrowserLink, method: &'static str) {
    let browser = browser.clone();
    tokio::spawn(async move { browser.perform(method, json!({})).await });
}
