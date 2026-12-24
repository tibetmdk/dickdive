//! Remembers which models are out of quota, so that they are left alone instead
//! of being asked in vain every time.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const AFTER_MINUTE_LIMIT: Duration = Duration::from_secs(20);
/// Not until tomorrow, because the time of the reset is only roughly known.
const AFTER_DAY_LIMIT: Duration = Duration::from_secs(30 * 60);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Limit {
    Minute,
    Day,
}

#[derive(Clone, Default)]
pub struct Rest(Arc<Mutex<HashMap<&'static str, (Limit, Instant)>>>);

impl Rest {
    pub fn begin(&self, model: &'static str, limit: Limit) {
        let duration = match limit {
            Limit::Minute => AFTER_MINUTE_LIMIT,
            Limit::Day => AFTER_DAY_LIMIT,
        };
        let until = Instant::now() + duration;
        self.0.lock().unwrap().insert(model, (limit, until));
    }

    /// The limit a model still has to recover from.
    pub fn of(&self, model: &str) -> Option<Limit> {
        let rests = self.0.lock().unwrap();
        let (limit, until) = rests.get(model)?;
        (Instant::now() < *until).then_some(*limit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rests_only_the_model_that_ran_out() {
        let rest = Rest::default();
        rest.begin("a", Limit::Day);
        assert_eq!(rest.of("a"), Some(Limit::Day));
        assert_eq!(rest.of("b"), None);
    }
}
