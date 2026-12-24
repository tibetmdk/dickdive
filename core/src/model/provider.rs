//! What every provider of answers has in common.

use std::time::Duration;

use anyhow::Result;
use futures_util::future::select_ok;
use futures_util::stream::BoxStream;

use super::Step;

/// The steps of an answer, as they come in.
pub type Steps = BoxStream<'static, Result<Step>>;

/// Why a provider gave no answer.
#[derive(Debug)]
pub struct Refusal {
    pub reason: anyhow::Error,
    /// Whether another model may still answer.
    pub is_temporary: bool,
}

impl Refusal {
    pub fn temporary(reason: anyhow::Error) -> Self {
        Self {
            reason,
            is_temporary: true,
        }
    }
}

/// Asks the second provider when the first one refuses or stays silent for
/// longer than `patience`, and returns whichever answer starts first.
pub async fn first_answer<T>(
    first: impl Future<Output = Result<T, Refusal>> + Send,
    second: impl Future<Output = Result<T, Refusal>> + Send,
    patience: Duration,
) -> Result<T, Refusal> {
    let mut first = Box::pin(first);
    match tokio::time::timeout(patience, &mut first).await {
        Ok(Err(refusal)) if refusal.is_temporary => second.await,
        Ok(answer) => answer,
        Err(_) => {
            let second: futures_util::future::BoxFuture<_> = Box::pin(second);
            select_ok([first as _, second])
                .await
                .map(|(answer, _)| answer)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::anyhow;

    const PATIENCE: Duration = Duration::from_millis(20);

    async fn after(millis: u64, answer: Result<&str, Refusal>) -> Result<&str, Refusal> {
        tokio::time::sleep(Duration::from_millis(millis)).await;
        answer
    }

    fn refusal(is_temporary: bool) -> Refusal {
        Refusal {
            reason: anyhow!("hayır"),
            is_temporary,
        }
    }

    #[tokio::test]
    async fn prefers_the_first_and_falls_back_on_the_second() {
        let quick = first_answer(after(0, Ok("ilk")), after(0, Ok("yedek")), PATIENCE);
        assert_eq!(quick.await.unwrap(), "ilk");

        let refused = first_answer(
            after(0, Err(refusal(true))),
            after(0, Ok("yedek")),
            PATIENCE,
        );
        assert_eq!(refused.await.unwrap(), "yedek");

        let slow = first_answer(after(500, Ok("ilk")), after(0, Ok("yedek")), PATIENCE);
        assert_eq!(slow.await.unwrap(), "yedek");

        let slow_backup =
            first_answer(after(60, Ok("ilk")), after(0, Err(refusal(true))), PATIENCE);
        assert_eq!(slow_backup.await.unwrap(), "ilk");
    }

    #[tokio::test]
    async fn does_not_ask_again_when_it_would_be_pointless() {
        let answer = first_answer(
            after(0, Err(refusal(false))),
            after(0, Ok("yedek")),
            PATIENCE,
        );
        assert!(answer.await.is_err());
    }
}
