//! The speech recogniser: Whisper, on the graphics card.

use std::path::Path;

use anyhow::{Context, Result};
use whisper_rs::{
    FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState,
};

use crate::RATE;

const LANGUAGE: &str = "tr";

/// Names it is likely to hear, so that it spells them right.
const HINT: &str =
    "YouTube'u aç, Vikipedi'de ara, şarkıyı durdur, sekmeyi kapat, Google, Brave, GitHub.";

/// What Whisper makes up when nobody speaks. It learned from subtitles.
const MADE_UP: [&str; 6] = [
    "altyazı",
    "izlediğiniz için teşekkür",
    "abone ol",
    "dinlediğiniz için teşekkür",
    "m.k.",
    "bir sonraki videoda",
];

pub struct Recogniser {
    state: WhisperState,
}

impl Recogniser {
    pub fn load(model: &Path) -> Result<Self> {
        whisper_rs::install_logging_hooks();
        let context = WhisperContext::new_with_params(model, WhisperContextParameters::default())
            .context("ses modeli yüklenemedi")?;
        Ok(Self {
            state: context.create_state()?,
        })
    }

    pub fn transcribe(&mut self, samples: &[f32]) -> Result<String> {
        // Anything shorter than a second is refused, so silence is added.
        let mut samples = samples.to_vec();
        samples.resize(samples.len().max(RATE + RATE / 10), 0.0);

        self.state.full(parameters(), &samples)?;
        let mut text = String::new();
        for segment in self.state.as_iter() {
            text += &segment.to_str_lossy()?;
        }
        let text = text.trim();
        Ok(if is_made_up(text) {
            String::new()
        } else {
            text.to_owned()
        })
    }
}

fn parameters() -> FullParams<'static, 'static> {
    let mut parameters = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    parameters.set_language(Some(LANGUAGE));
    parameters.set_initial_prompt(HINT);
    parameters.set_no_context(true);
    parameters.set_no_timestamps(true);
    parameters.set_single_segment(true);
    parameters.set_suppress_nst(true);
    // Trying again with more freedom takes long and rarely helps.
    parameters.set_temperature_inc(0.0);
    parameters.set_print_progress(false);
    parameters.set_print_realtime(false);
    parameters.set_print_timestamps(false);
    parameters
}

fn is_made_up(text: &str) -> bool {
    let text = text.replace('İ', "i").replace('I', "ı").to_lowercase();
    MADE_UP.iter().any(|phrase| text.contains(phrase))
        || HINT.to_lowercase().contains(&text) && text.contains(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_what_whisper_makes_up() {
        assert!(is_made_up("Altyazı M.K."));
        assert!(is_made_up("İzlediğiniz için teşekkür ederim."));
        assert!(!is_made_up("şarkıyı durdur"));
        assert!(!is_made_up("YouTube'u aç, lofi ara, ilk videoyu başlat."));
    }
}
