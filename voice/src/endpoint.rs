//! Notices when somebody starts and stops speaking.

use std::path::Path;

use anyhow::{Context, Result};
use whisper_rs::{WhisperVadContext, WhisperVadContextParams};

use crate::RATE;

/// Probability from which a moment counts as speech.
const SPEECH: f32 = 0.5;
/// How much of the recording is looked at each time.
const WINDOW: usize = RATE * 2;

/// A sentence is over after this much silence: long enough to take a breath.
const PAUSE: usize = RATE * 9 / 10;
/// Gives up when nobody says anything.
const PATIENCE: usize = RATE * 6;
const LONGEST: usize = RATE * 28;

#[derive(Debug, PartialEq)]
pub enum Moment {
    Waiting,
    Speaking,
    /// Silent, but perhaps only for a breath.
    Pausing,
    Finished,
    /// Nobody spoke.
    Nothing,
}

pub struct Detector {
    context: WhisperVadContext,
    timeline: Timeline,
}

impl Detector {
    pub fn load(model: &Path) -> Result<Self> {
        let mut parameters = WhisperVadContextParams::new();
        parameters.set_n_threads(2);
        let model = model.to_str().context("ses modelinin yolu okunamıyor")?;
        let context =
            WhisperVadContext::new(model, parameters).context("ses algılayıcı yüklenemedi")?;
        Ok(Self {
            context,
            timeline: Timeline::default(),
        })
    }

    /// Looks at the end of the recording and tells what is going on.
    pub fn judge(&mut self, recording: &[f32]) -> Result<Moment> {
        let start = recording.len().saturating_sub(WINDOW);
        let window = &recording[start..];
        self.context.detect_speech(window)?;
        let moments = self.context.probabilities();
        let latest = moments
            .iter()
            .rposition(|probability| *probability >= SPEECH);
        let spoken_until = latest.map(|index| start + (index + 1) * window.len() / moments.len());
        Ok(self.timeline.update(recording.len(), spoken_until))
    }

    /// Where the latest speech ended.
    pub fn spoken_until(&self) -> usize {
        self.timeline.spoken_until
    }
}

#[derive(Default)]
struct Timeline {
    spoken_until: usize,
}

impl Timeline {
    fn update(&mut self, now: usize, spoken_until: Option<usize>) -> Moment {
        self.spoken_until = self.spoken_until.max(spoken_until.unwrap_or(0));
        let silence = now - self.spoken_until.min(now);
        match self.spoken_until {
            0 if now >= PATIENCE => Moment::Nothing,
            0 => Moment::Waiting,
            _ if silence >= PAUSE || now >= LONGEST => Moment::Finished,
            _ if silence >= PAUSE / 4 => Moment::Pausing,
            _ => Moment::Speaking,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_a_sentence_from_start_to_end() {
        let mut timeline = Timeline::default();
        assert_eq!(timeline.update(RATE, None), Moment::Waiting);
        assert_eq!(timeline.update(RATE * 2, Some(RATE * 2)), Moment::Speaking);
        assert_eq!(
            timeline.update(RATE * 5 / 2, Some(RATE * 2)),
            Moment::Pausing
        );
        assert_eq!(timeline.update(RATE * 3, Some(RATE * 3)), Moment::Speaking);
        assert_eq!(timeline.update(RATE * 4, None), Moment::Finished);
    }

    #[test]
    fn gives_up_on_silence_and_on_endless_speech() {
        assert_eq!(Timeline::default().update(PATIENCE, None), Moment::Nothing);
        assert_eq!(
            Timeline::default().update(LONGEST, Some(LONGEST)),
            Moment::Finished
        );
    }
}
