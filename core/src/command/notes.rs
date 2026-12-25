//! What was asked and answered lately. Every request starts a conversation of its
//! own, and these few lines let it understand "close it again".

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Later requests are not about the earlier ones any more.
const REMEMBERED: Duration = Duration::from_secs(600);
const MOST: usize = 5;
const LONGEST: usize = 200;

#[derive(Clone, Default)]
pub struct Notes(Arc<Mutex<VecDeque<Note>>>);

struct Note {
    since: Instant,
    request: String,
    outcome: String,
}

impl Notes {
    pub fn add(&self, request: &str, outcome: &str) {
        let mut notes = self.0.lock().unwrap();
        if notes.len() == MOST {
            notes.pop_front();
        }
        notes.push_back(Note {
            since: Instant::now(),
            request: shorten(request),
            outcome: shorten(outcome),
        });
    }

    /// What was asked for last, unless that is long ago.
    pub fn latest_request(&self) -> Option<String> {
        let notes = self.0.lock().unwrap();
        let latest = notes
            .back()
            .filter(|note| note.since.elapsed() < REMEMBERED);
        latest.map(|note| note.request.clone())
    }

    /// Returns nothing when there is nothing recent.
    pub fn recent(&self) -> Option<String> {
        let notes = self.0.lock().unwrap();
        let lines: Vec<String> = notes
            .iter()
            .filter(|note| note.since.elapsed() < REMEMBERED)
            .map(|note| format!("- İstek: {} | Sonuç: {}", note.request, note.outcome))
            .collect();
        (!lines.is_empty()).then(|| {
            format!(
                "Önceki istekler, bitti. Yalnızca yeni isteği anlamak için, tekrar yapma:\n{}",
                lines.join("\n")
            )
        })
    }
}

fn shorten(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    line.chars().take(LONGEST).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_latest_few_in_short() {
        let notes = Notes::default();
        assert_eq!(notes.recent(), None);
        assert_eq!(notes.latest_request(), None);
        for number in 0..=MOST {
            notes.add(&format!("istek {number}"), &"uzun\ncevap ".repeat(100));
        }
        let recent = notes.recent().unwrap();
        assert!(!recent.contains("istek 0") && recent.contains("istek 5"));
        assert_eq!(recent.lines().count(), 1 + MOST);
        assert!(recent.lines().all(|line| line.chars().count() < 250));
    }
}
