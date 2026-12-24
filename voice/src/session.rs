//! One recording, from opening the microphone to the finished sentence.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

use anyhow::Result;

use crate::RATE;
use crate::endpoint::{Detector, Moment};
use crate::event::{Command, Event};
use crate::microphone::Microphone;
use crate::recogniser::Recogniser;

/// How often the words so far are shown.
const REFRESH: Duration = Duration::from_millis(600);

pub struct Models {
    speech: PathBuf,
    detector: PathBuf,
    recogniser: Option<Recogniser>,
}

impl Models {
    pub fn new(speech: PathBuf, detector: PathBuf) -> Self {
        Self {
            speech,
            detector,
            recogniser: None,
        }
    }

    fn load(&mut self) -> Result<&mut Recogniser> {
        if self.recogniser.is_none() {
            self.recogniser = Some(Recogniser::load(&self.speech)?);
        }
        Ok(self.recogniser.as_mut().expect("just loaded"))
    }
}

pub fn run(models: &mut Models, commands: &Receiver<Command>) -> Result<Event> {
    let sound = record(Microphone::open()?);
    // Loading takes a moment, but the recording has already begun.
    let mut listener = Listener {
        detector: Detector::load(&models.detector)?,
        recogniser: models.load()?,
        recording: Vec::with_capacity(RATE * 30),
        words: String::new(),
        words_cover: 0,
        refreshed: Instant::now(),
    };
    while let Ok(samples) = sound.recv() {
        listener.recording.extend(samples);
        listener.recording.extend(sound.try_iter().flatten());
        let command = match commands.try_recv() {
            Ok(command) => Some(command),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => return Ok(Event::Nothing),
        };
        if let Some(ending) = listener.advance(command)? {
            return Ok(ending);
        }
    }
    // The microphone ended by itself.
    listener.conclude()
}

/// Reads the microphone in the background, so that nothing is missed while the
/// recogniser is busy. Ends when nobody wants the sound any more.
fn record(mut microphone: Microphone) -> Receiver<Vec<f32>> {
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        while let Some(samples) = microphone.read() {
            let level = loudness(&samples);
            if sender.send(samples).is_err() {
                break;
            }
            Event::Level(level).send();
        }
    });
    receiver
}

struct Listener<'a> {
    detector: Detector,
    recogniser: &'a mut Recogniser,
    recording: Vec<f32>,
    words: String,
    /// How much of the recording the words are made from.
    words_cover: usize,
    refreshed: Instant,
}

impl Listener<'_> {
    /// Deals with what was recorded since last time. Returns how it ended.
    fn advance(&mut self, command: Option<Command>) -> Result<Option<Event>> {
        let moment = self.detector.judge(&self.recording)?;
        if command == Some(Command::Finish) {
            return self.conclude().map(Some);
        }
        match moment {
            Moment::Waiting => {}
            Moment::Speaking if self.refreshed.elapsed() < REFRESH => {}
            Moment::Speaking => self.refresh()?,
            // Used to get the sentence ready, in case this is the end of it.
            Moment::Pausing if self.is_covered() => {}
            Moment::Pausing => self.refresh()?,
            Moment::Finished => return self.conclude().map(Some),
            Moment::Nothing => return Ok(Some(Event::Nothing)),
        }
        Ok(None)
    }

    fn is_covered(&self) -> bool {
        self.words_cover >= self.detector.spoken_until()
    }

    fn refresh(&mut self) -> Result<()> {
        self.transcribe()?;
        Event::Partial(self.words.clone()).send();
        Ok(())
    }

    fn transcribe(&mut self) -> Result<()> {
        self.words_cover = self.recording.len();
        self.words = self.recogniser.transcribe(&self.recording)?;
        self.refreshed = Instant::now();
        Ok(())
    }

    fn conclude(&mut self) -> Result<Event> {
        if self.detector.spoken_until() == 0 {
            return Ok(Event::Nothing);
        }
        if !self.is_covered() {
            self.transcribe()?;
        }
        Ok(match std::mem::take(&mut self.words) {
            words if words.is_empty() => Event::Nothing,
            words => Event::Final(words),
        })
    }
}

fn loudness(samples: &[f32]) -> f32 {
    let energy: f32 = samples.iter().map(|sample| sample * sample).sum();
    let decibels = 10.0 * (energy / samples.len() as f32 + 1e-9).log10();
    // From a quiet room to a raised voice.
    ((decibels + 55.0) / 40.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_loudness_between_silence_and_shouting() {
        assert_eq!(loudness(&[0.0; 100]), 0.0);
        assert_eq!(loudness(&[0.9; 100]), 1.0);
        let speech = loudness(&[0.03; 100]);
        assert!((0.3..0.8).contains(&speech), "{speech}");
    }
}
