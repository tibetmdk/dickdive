//! Messages exchanged with the Gemini Live API.

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use serde::Deserialize;
use serde_json::{Value, json};

use super::tools;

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
    TurnOver,
    /// Allows going on with this conversation in a later connection.
    Resumable(String),
}

/// `earlier` continues an earlier conversation.
pub fn setup(model: &str, earlier: Option<&str>) -> Value {
    json!({ "setup": {
        "model": format!("models/{model}"),
        "generationConfig": {
            // These models only speak, so their words are taken from the transcription.
            "responseModalities": ["AUDIO"],
            "mediaResolution": "MEDIA_RESOLUTION_HIGH",
        },
        "systemInstruction": { "parts": [{ "text": INSTRUCTIONS }] },
        "tools": [{ "functionDeclarations": tools::declarations() }],
        "inputAudioTranscription": {},
        "outputAudioTranscription": {},
        "contextWindowCompression": { "slidingWindow": {} },
        "sessionResumption": earlier.map_or(json!({}), |handle| json!({ "handle": handle })),
    } })
}

/// A request with the picture it is about. Sent one after the other, the model
/// may answer the words before it has looked at the picture.
pub fn request(text: &str, jpeg: &[u8]) -> Value {
    json!({ "clientContent": {
        "turns": [{ "role": "user", "parts": [enclosed(jpeg), { "text": text }] }],
        "turnComplete": true,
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

/// How a call went, and what the screen looks like after it. The picture has to
/// be part of the answer: measured apart from it, the model overlooked it.
pub fn outcome(call: &Call, outcome: &Result<String, String>, jpeg: Option<&[u8]>) -> Value {
    let response = match outcome {
        Ok(done) => json!({ "done": done }),
        Err(reason) => json!({ "error": reason }),
    };
    let pictures: Vec<Value> = jpeg.map(enclosed).into_iter().collect();
    json!({ "toolResponse": { "functionResponses": [
        { "id": call.id, "name": call.name, "response": response, "parts": pictures }
    ] } })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Message {
    setup_complete: Option<Value>,
    server_content: Option<Content>,
    tool_call: Option<ToolCall>,
    tool_call_cancellation: Option<Cancellation>,
    session_resumption_update: Option<Resumption>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Content {
    input_transcription: Option<Transcription>,
    output_transcription: Option<Transcription>,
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Resumption {
    new_handle: Option<String>,
    #[serde(default)]
    resumable: bool,
}

/// One message can hold several events. Those of no interest are left out.
pub fn read(message: &[u8]) -> serde_json::Result<Vec<Event>> {
    let message: Message = serde_json::from_slice(message)?;
    let mut events = Vec::new();
    events.extend(message.setup_complete.map(|_| Event::Ready));
    if let Some(content) = &message.server_content {
        let words = |words: &Option<Transcription>| words.as_ref().map(|words| words.text.clone());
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
    events.extend(
        message
            .session_resumption_update
            .filter(|update| update.resumable)
            .and_then(|update| update.new_handle)
            .map(Event::Resumable),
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
