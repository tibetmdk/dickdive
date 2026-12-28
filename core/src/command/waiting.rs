//! Dealing with things that may not be there.

use anyhow::Result;
use tokio::time::{Instant, sleep_until};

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
