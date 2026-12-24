//! Reads an answer written as lines: JSON lines are calls, the rest is text.

use anyhow::{Context, Result};

use crate::model::{Step, call};

#[derive(Default)]
pub struct Decoder {
    line: String,
    /// Whether part of the current line has been passed on as text.
    is_text: bool,
}

impl Decoder {
    pub fn push(&mut self, chunk: &str) -> Result<Vec<Step>> {
        let mut steps = Vec::new();
        for piece in chunk.split_inclusive('\n') {
            self.line.push_str(piece);
            // Text is shown while it is being written; a call has to be complete.
            if piece.ends_with('\n') {
                steps.extend(self.end_line()?);
            } else if self.is_text || self.starts_as_text() {
                steps.extend(self.flush_text());
                self.is_text = true;
            }
        }
        Ok(steps)
    }

    pub fn finish(&mut self) -> Result<Vec<Step>> {
        self.end_line().map(Vec::from_iter)
    }

    fn starts_as_text(&self) -> bool {
        let start = self.line.trim_start().chars().next();
        start.is_some_and(|first| first != '{' && first != '`')
    }

    fn end_line(&mut self) -> Result<Option<Step>> {
        let is_text = std::mem::take(&mut self.is_text) || self.starts_as_text();
        if is_text {
            return Ok(self.flush_text());
        }
        let line = std::mem::take(&mut self.line);
        let line = line.trim();
        // Blank lines and code fences mean nothing.
        if line.is_empty() || line.starts_with('`') {
            return Ok(None);
        }
        let call = serde_json::from_str(line).context("modelin cevabı anlaşılamadı")?;
        let step = call::into_step(call).context("model bilinmeyen bir işlem istedi")?;
        Ok(Some(step))
    }

    fn flush_text(&mut self) -> Option<Step> {
        let text = std::mem::take(&mut self.line);
        (!text.is_empty()).then_some(Step::Say(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Action;

    fn decode(answer: &str, size: usize) -> Vec<Step> {
        let mut decoder = Decoder::default();
        let letters: Vec<char> = answer.chars().collect();
        let mut steps: Vec<Step> = letters
            .chunks(size)
            .flat_map(|chunk| decoder.push(&chunk.iter().collect::<String>()).unwrap())
            .collect();
        steps.extend(decoder.finish().unwrap());
        steps
    }

    #[test]
    fn reads_calls_however_they_are_split() {
        let answer = "```json\n{\"name\":\"click\",\"args\":{\"ref\":9,\"remaining\":\"tam ekran\"}}\n{\"name\":\"back\",\"args\":{\"remaining\":\"\"}}\n```";
        let expected = [
            Step::Act {
                action: Action::Click { reference: 9 },
                last: false,
            },
            Step::Act {
                action: Action::Back,
                last: true,
            },
        ];
        for size in [1, 5, 500] {
            assert_eq!(decode(answer, size), expected);
        }
    }

    #[test]
    fn passes_text_on_while_it_is_written() {
        let mut decoder = Decoder::default();
        assert_eq!(decoder.push("Işık ").unwrap(), [Step::Say("Işık ".into())]);
        assert_eq!(decoder.push("açık.").unwrap(), [Step::Say("açık.".into())]);
        assert_eq!(decoder.finish().unwrap(), []);
    }

    #[test]
    fn rejects_broken_calls() {
        assert!(
            Decoder::default()
                .push("{\"name\":\"rm\",\"args\":{}}\n")
                .is_err()
        );
        assert!(Decoder::default().push("{\"name\":\n").is_err());
    }
}
