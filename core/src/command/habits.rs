//! Remembers what simple requests came down to, so that the model does not have
//! to be asked about them every time.
//!
//! A request becomes a habit once the model has answered it the same way twice.
//! Kept on this computer only.

use std::path::{Path, PathBuf};

use anyhow::Result;
use serde::{Deserialize, Serialize};

use super::phrase::Phrase;

const TIMES_TO_LEARN: u32 = 2;
const LIMIT: usize = 300;

/// Requests with these mean something else each time.
const CHANGING_WORDS: [&str; 24] = [
    "ilk",
    "ilkini",
    "son",
    "sonuncu",
    "ikinci",
    "ikincisini",
    "ucuncu",
    "ucuncusunu",
    "en",
    "yeni",
    "bu",
    "bunun",
    "buradaki",
    "o",
    "onu",
    "onun",
    "sonraki",
    "onceki",
    "baska",
    "diger",
    "bugun",
    "bugunku",
    "tekrar",
    "rastgele",
];

/// Something a request can come down to, in terms that outlive the page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Deed {
    Open { address: String },
    Click { role: String, name: String },
}

#[derive(Debug, Serialize, Deserialize)]
struct Habit {
    request: String,
    /// The site it was asked on. Opening something works from anywhere, but the
    /// words may still mean something else elsewhere.
    site: String,
    deed: Deed,
    times: u32,
}

#[derive(Default)]
pub struct Habits {
    list: Vec<Habit>,
    file: Option<PathBuf>,
}

impl Habits {
    /// Starts out empty when there is no file yet, or an unreadable one.
    pub fn load(file: PathBuf) -> Self {
        let list = std::fs::read(&file)
            .ok()
            .and_then(|json| serde_json::from_slice(&json).ok())
            .unwrap_or_default();
        Self {
            list,
            file: Some(file),
        }
    }

    pub fn recall(&self, request: &str, site: &str) -> Option<Deed> {
        let habit = &self.list[self.position(&key(request)?, site)?];
        (habit.times >= TIMES_TO_LEARN).then(|| habit.deed.clone())
    }

    /// Takes note of what a request came down to this time.
    pub fn note(&mut self, request: &str, site: &str, deed: Deed) {
        let Some(request) = key(request) else {
            return;
        };
        let known = self
            .position(&request, site)
            .map(|position| self.list.remove(position));
        let times = match known {
            Some(habit) if habit.deed == deed => habit.times + 1,
            _ => 1,
        };
        self.list.push(Habit {
            request,
            site: site.to_owned(),
            deed,
            times,
        });
        // The front holds what was not used for longest.
        let surplus = self.list.len().saturating_sub(LIMIT);
        self.list.drain(..surplus);
        self.save();
    }

    pub fn forget(&mut self, request: &str, site: &str) {
        let position = key(request).and_then(|request| self.position(&request, site));
        if let Some(position) = position {
            self.list.remove(position);
            self.save();
        }
    }

    fn position(&self, request: &str, site: &str) -> Option<usize> {
        self.list
            .iter()
            .position(|habit| habit.request == request && habit.site == site)
    }

    fn save(&self) {
        let Some(file) = &self.file else {
            return;
        };
        if let Err(error) = write(file, &self.list) {
            tracing::warn!("cannot save habits: {error:#}");
        }
    }
}

/// Replaces the file in one go, so that it is never half written.
fn write(file: &Path, list: &[Habit]) -> Result<()> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let draft = file.with_extension("new");
    std::fs::write(&draft, serde_json::to_vec_pretty(list)?)?;
    std::fs::rename(draft, file)?;
    Ok(())
}

/// The form requests are compared in, or nothing if it cannot become a habit.
fn key(request: &str) -> Option<String> {
    let phrase = Phrase::new(request);
    let words = phrase.words();
    let is_stable = !words.iter().any(|word| CHANGING_WORDS.contains(word));
    (is_stable && !words.is_empty()).then(|| words.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn click(name: &str) -> Deed {
        Deed::Click {
            role: "button".into(),
            name: name.into(),
        }
    }

    #[test]
    fn learns_what_happened_twice_the_same_way() {
        let mut habits = Habits::default();
        habits.note("Ekranı karart", "a.com", click("Koyu"));
        assert_eq!(habits.recall("ekranı karart", "a.com"), None);
        habits.note("ekranı karart.", "a.com", click("Koyu"));
        assert_eq!(habits.recall("ekranı karart", "a.com"), Some(click("Koyu")));
        assert_eq!(habits.recall("ekranı karart", "b.com"), None);
    }

    #[test]
    fn starts_over_when_the_answer_changes_or_is_wrong() {
        let mut habits = Habits::default();
        habits.note("karart", "a.com", click("Koyu"));
        habits.note("karart", "a.com", click("Gece"));
        assert_eq!(habits.recall("karart", "a.com"), None);
        habits.note("karart", "a.com", click("Gece"));
        habits.forget("karart", "a.com");
        assert_eq!(habits.recall("karart", "a.com"), None);
    }

    #[test]
    fn never_learns_requests_that_change_their_meaning() {
        let mut habits = Habits::default();
        for request in [
            "ilk haberi aç",
            "bunun ingilizcesine geç",
            "en yeni videoyu aç",
        ] {
            habits.note(request, "a.com", click("x"));
            habits.note(request, "a.com", click("x"));
            assert_eq!(habits.recall(request, "a.com"), None, "{request}");
        }
    }

    #[test]
    fn survives_a_restart() {
        let file =
            std::env::temp_dir().join(format!("dickdive-habits-{}.json", std::process::id()));
        let mut habits = Habits::load(file.clone());
        habits.note("karart", "a.com", click("Koyu"));
        habits.note("karart", "a.com", click("Koyu"));
        assert_eq!(
            Habits::load(file.clone()).recall("karart", "a.com"),
            Some(click("Koyu"))
        );
        std::fs::remove_file(file).unwrap();
    }
}
