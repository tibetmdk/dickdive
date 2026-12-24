//! Turns the streamed response into steps.

use anyhow::{Context, Result};
use serde::Deserialize;
use serde_json::Value;

use super::call;
use crate::model::Step;

const EVENT_PREFIX: &[u8] = b"data:";

/// Collects bytes until a line is complete. Working on bytes keeps letters
/// intact when the network splits them in the middle.
#[derive(Default)]
pub struct Decoder {
    buffer: Vec<u8>,
}

impl Decoder {
    pub fn push(&mut self, chunk: &[u8]) -> Result<Vec<Step>> {
        self.buffer.extend_from_slice(chunk);
        let mut steps = Vec::new();
        while let Some(end) = self.buffer.iter().position(|byte| *byte == b'\n') {
            let line: Vec<u8> = self.buffer.drain(..=end).collect();
            if let Some(event) = line.strip_prefix(EVENT_PREFIX) {
                let event: Event =
                    serde_json::from_slice(event).context("modelin cevabı anlaşılamadı")?;
                for part in event.into_parts() {
                    steps.extend(part.into_step()?);
                }
            }
        }
        Ok(steps)
    }
}

#[derive(Deserialize)]
struct Event {
    #[serde(default)]
    candidates: Vec<Candidate>,
}

#[derive(Deserialize)]
struct Candidate {
    content: Option<Content>,
}

#[derive(Deserialize)]
struct Content {
    #[serde(default)]
    parts: Vec<Part>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Part {
    text: Option<String>,
    #[serde(default)]
    thought: bool,
    function_call: Option<Value>,
}

impl Event {
    fn into_parts(self) -> impl Iterator<Item = Part> {
        self.candidates
            .into_iter()
            .take(1)
            .filter_map(|candidate| candidate.content)
            .flat_map(|content| content.parts)
    }
}

impl Part {
    fn into_step(self) -> Result<Option<Step>> {
        if let Some(call) = self.function_call {
            return call::into_step(call)
                .map(Some)
                .context("model bilinmeyen bir işlem istedi");
        }
        let text = self.text.filter(|text| !self.thought && !text.is_empty());
        Ok(text.map(Step::Say))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Action;

    const RESPONSE: &str = concat!(
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"Düşünce\",\"thought\":true},{\"text\":\"Işık \"}]}}]}\r\n\r\n",
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"functionCall\":{\"name\":\"highlight\",\"args\":{\"ref\":8,\"note\":\"Burada\"}}}]}}]}\r\n\r\n",
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"functionCall\":{\"name\":\"click\",\"args\":{\"ref\":3}}}]},\"finishReason\":\"STOP\"}]}\r\n\r\n",
        "data: {\"usageMetadata\":{}}\r\n\r\n",
    );

    #[test]
    fn reads_steps_however_the_bytes_are_split() {
        let expected = [
            Step::Say("Işık ".into()),
            Step::Act {
                action: Action::Highlight {
                    reference: 8,
                    note: "Burada".into(),
                },
                last: true,
            },
            Step::Act {
                action: Action::Click { reference: 3 },
                last: true,
            },
        ];
        for size in [1, 7, RESPONSE.len()] {
            let mut decoder = Decoder::default();
            let steps: Vec<Step> = RESPONSE
                .as_bytes()
                .chunks(size)
                .flat_map(|chunk| decoder.push(chunk).unwrap())
                .collect();
            assert_eq!(steps, expected);
        }
    }
}
