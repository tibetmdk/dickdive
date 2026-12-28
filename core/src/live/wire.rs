//! Messages exchanged with the Gemini Live API.

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use serde::Deserialize;
use serde_json::{Value, json};

use super::tools;

/// About a dozen pictures. Each one more makes every step a little slower.
const MOST_REMEMBERED: u32 = 16_000;

const INSTRUCTIONS: &str = include_str!("instructions.txt");

/// Something the model wants done.
#[derive(Debug, Clone, Deserialize)]
pub struct Call {
    #[serde(default)]
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub args: Value,
}

#[derive(Debug)]
pub enum Event {
    Ready,
    Call(Call),
    /// The person changed their mind before these were done.
    Cancelled(Vec<String>),
    /// Words of the person, as they are recognised.
    Heard(String),
    /// Words of the model.
    Said(String),
    /// Something new was said to the model before it was done.
    Interrupted,
    TurnOver,
}

/// Without this, short words are taken for Spanish or German ones.
const LANGUAGE: &str = "tr-TR";
/// Silence after which somebody has finished speaking. Left to itself the model
/// waits for 0.8 seconds. With 0.3 it cuts people off who stop to think.
const PAUSE_MS: u32 = 500;

/// Things often said, which are easily misheard.
const OFTEN_SAID: [&str; 22] = [
    "Brave",
    "YouTube",
    "Discord",
    "Steam",
    "tarayıcı",
    "sekme",
    "terminal",
    "geri aç",
    "geri gel",
    "biraz daha",
    "aşağı kaydır",
    "yukarı kaydır",
    "sustur",
    "sesini aç",
    "sağırlaştır",
    "mikrofonumu kapat",
    "tam ekran yap",
    "simge durumuna küçült",
    "kaydet",
    "gönder",
    "evet",
    "hayır",
];

/// `names` are likely to be said as well, such as those of the open applications.
pub fn setup(model: &str, names: &[String]) -> Value {
    let words: Vec<&str> = OFTEN_SAID
        .into_iter()
        .chain(names.iter().map(String::as_str))
        .collect();
    json!({ "setup": {
        "model": format!("models/{model}"),
        "generationConfig": {
            // These models only speak, so their words are taken from the transcription.
            "responseModalities": ["AUDIO"],
            "mediaResolution": "MEDIA_RESOLUTION_HIGH",
        },
        "systemInstruction": { "parts": [{ "text": INSTRUCTIONS }] },
        "tools": [{ "functionDeclarations": tools::declarations() }],
        "inputAudioTranscription": { "languageCodes": [LANGUAGE], "customVocabulary": words },
        "outputAudioTranscription": {},
        "realtimeInputConfig": {
            "automaticActivityDetection": { "silenceDurationMs": PAUSE_MS },
        },
        "contextWindowCompression": {
            "triggerTokens": MOST_REMEMBERED,
            "slidingWindow": { "targetTokens": MOST_REMEMBERED / 2 },
        },
    } })
}

/// A request with the picture it is about. Sent one after the other, the model
/// may answer the words before it has looked at the picture.
pub fn request(text: &str, note: Option<&str>, jpeg: &[u8]) -> Value {
    let mut parts = vec![enclosed(jpeg), json!({ "text": text })];
    parts.extend(note.map(|note| json!({ "text": note })));
    json!({ "clientContent": {
        "turns": [{ "role": "user", "parts": parts }],
        "turnComplete": true,
    } })
}

pub fn mention(text: &str) -> Value {
    known(json!([{ "text": text }]))
}

pub fn mention_picture(text: &str, jpeg: &[u8]) -> Value {
    known(json!([{ "text": text }, enclosed(jpeg)]))
}

/// Something to know, which the model does not react to.
fn known(parts: Value) -> Value {
    json!({ "clientContent": {
        "turns": [{ "role": "user", "parts": parts }],
        "turnComplete": false,
    } })
}

fn enclosed(jpeg: &[u8]) -> Value {
    json!({ "inlineData": { "mimeType": "image/jpeg", "data": BASE64_STANDARD.encode(jpeg) } })
}

pub fn picture(jpeg: &[u8]) -> Value {
    media("video", "image/jpeg", jpeg)
}

pub fn sound(samples: &[u8]) -> Value {
    media("audio", "audio/pcm;rate=16000", samples)
}

fn media(kind: &str, mime_type: &str, bytes: &[u8]) -> Value {
    let data = BASE64_STANDARD.encode(bytes);
    json!({ "realtimeInput": { kind: { "mimeType": mime_type, "data": data } } })
}

/// How a call went. What the screen looks like after it follows as a request of
/// its own: pictures inside this message reach the model too blurred to aim by.
/// It is silent, or else the model would go on before it has seen the picture.
pub fn outcome(call: &Call, outcome: &Result<String, String>) -> Value {
    let response = match outcome {
        Ok(done) => json!({ "done": done }),
        Err(reason) => json!({ "error": reason }),
    };
    json!({ "toolResponse": { "functionResponses": [
        { "id": call.id, "name": call.name, "response": response, "scheduling": "SILENT" }
    ] } })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Message {
    setup_complete: Option<Value>,
    server_content: Option<Content>,
    tool_call: Option<ToolCall>,
    tool_call_cancellation: Option<Cancellation>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Content {
    input_transcription: Option<Transcription>,
    output_transcription: Option<Transcription>,
    #[serde(default)]
    interrupted: bool,
    #[serde(default)]
    turn_complete: bool,
}

#[derive(Deserialize)]
struct Transcription {
    #[serde(default)]
    text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ToolCall {
    function_calls: Vec<Call>,
}

#[derive(Deserialize)]
struct Cancellation {
    ids: Vec<String>,
}

/// One message can hold several events. Those of no interest are left out.
pub fn read(message: &[u8]) -> serde_json::Result<Vec<Event>> {
    let message: Message = serde_json::from_slice(message)?;
    let mut events = Vec::new();
    events.extend(message.setup_complete.map(|_| Event::Ready));
    if let Some(content) = &message.server_content {
        let words = |words: &Option<Transcription>| words.as_ref().map(|words| words.text.clone());
        events.extend(content.interrupted.then_some(Event::Interrupted));
        events.extend(words(&content.input_transcription).map(Event::Heard));
        events.extend(words(&content.output_transcription).map(Event::Said));
    }
    let calls = message.tool_call.map(|call| call.function_calls);
    events.extend(calls.into_iter().flatten().map(Event::Call));
    events.extend(
        message
            .tool_call_cancellation
            .map(|it| Event::Cancelled(it.ids)),
    );
    if message
        .server_content
        .is_some_and(|content| content.turn_complete)
    {
        events.push(Event::TurnOver);
    }
    Ok(events)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_calls_and_the_end_of_a_turn() {
        let call = br#"{"toolCall":{"functionCalls":[{"id":"1","name":"click","args":{"x":5}}]}}"#;
        assert!(matches!(&read(call).unwrap()[..], [Event::Call(call)] if call.args["x"] == 5));
        let end =
            br#"{"serverContent":{"outputTranscription":{"text":"Tamam"},"turnComplete":true}}"#;
        assert!(matches!(
            &read(end).unwrap()[..],
            [Event::Said(_), Event::TurnOver]
        ));
    }

    #[test]
    fn ignores_what_it_does_not_know() {
        assert!(
            read(br#"{"usageMetadata":{"totalTokenCount":5}}"#)
                .unwrap()
                .is_empty()
        );
    }
}
