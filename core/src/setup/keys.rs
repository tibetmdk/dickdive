//! Tries a key before it is kept, so that nobody finds out later that it was
//! copied by half.

use std::fs::{self, DirBuilder, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};
use clap::ValueEnum;
use reqwest::header::{AUTHORIZATION, HeaderName, HeaderValue};
use reqwest::{Client, StatusCode};
use serde::Serialize;

use crate::settings;

const PATIENCE: Duration = Duration::from_secs(10);

const EMPTY: &str = "Önce anahtarı yapıştır.";
const NOT_A_KEY: &str = "Bu bir anahtara benzemiyor. Yalnızca anahtarın kendisini yapıştır.";
const REFUSED: &str =
    "Bu anahtar kabul edilmedi. Eksik kopyalanmış olabilir, yeniden kopyalayıp yapıştır.";
const NOT_ALLOWED: &str = "Anahtar doğru, ama bu hesap ya da ülke için izin yok.";
const BUSY: &str = "Anahtarın şu anki sınırı dolmuş. Bir dakika sonra yeniden dene.";
const UNREACHABLE: &str = "Sunucuya ulaşılamadı. İnternet bağlantını denetle.";

#[derive(Clone, Copy, ValueEnum)]
pub enum Service {
    Gemini,
    Jev,
}

/// The reason is for the person to read.
#[derive(Serialize)]
pub struct Verdict {
    ok: bool,
    reason: Option<String>,
}

pub async fn take(service: Service, pasted: &str) -> Verdict {
    let result = try_and_keep(service, pasted).await;
    Verdict {
        ok: result.is_ok(),
        reason: result.err(),
    }
}

async fn try_and_keep(service: Service, pasted: &str) -> Result<(), String> {
    let key = clean(pasted)?;
    let request = match service {
        Service::Gemini => {
            let address = settings::model_url()
                .unwrap_or_else(|| "https://generativelanguage.googleapis.com/v1beta".to_owned());
            let model = crate::live::MODEL;
            let name = HeaderName::from_static("x-goog-api-key");
            ask(format!("{address}/models/{model}"), name, &key).await
        }
        Service::Jev => {
            let address = settings::judge_url().unwrap_or_else(|| crate::judge::ADDRESS.to_owned());
            let key = format!("Bearer {key}");
            ask(format!("{address}/v1/models"), AUTHORIZATION, &key).await
        }
    };
    judge(request.map_err(|_| UNREACHABLE)?)?;
    let file = match service {
        Service::Gemini => settings::model_key_file(),
        Service::Jev => settings::judge_key_file(),
    };
    file.and_then(|file| keep(&file, &key))
        .map_err(|error| format!("Anahtar kaydedilemedi: {error:#}"))
}

/// People copy a space, a line break or quotation marks along with it.
fn clean(pasted: &str) -> Result<String, &'static str> {
    let key = pasted.trim().trim_matches(['"', '\'']).trim();
    if key.is_empty() {
        return Err(EMPTY);
    }
    let is_plain = key.chars().all(|letter| letter.is_ascii_graphic());
    if is_plain && key.len() >= 8 && !key.contains("://") {
        Ok(key.to_owned())
    } else {
        Err(NOT_A_KEY)
    }
}

async fn ask(address: String, name: HeaderName, key: &str) -> Result<StatusCode> {
    let mut key = HeaderValue::from_str(key)?;
    key.set_sensitive(true);
    let http = Client::builder().timeout(PATIENCE).build()?;
    Ok(http.get(address).header(name, key).send().await?.status())
}

fn judge(status: StatusCode) -> Result<(), String> {
    match status {
        status if status.is_success() => Ok(()),
        StatusCode::BAD_REQUEST | StatusCode::UNAUTHORIZED => Err(REFUSED.to_owned()),
        StatusCode::FORBIDDEN | StatusCode::NOT_FOUND => Err(NOT_ALLOWED.to_owned()),
        StatusCode::TOO_MANY_REQUESTS => Err(BUSY.to_owned()),
        status => Err(format!(
            "Sunucu şu an cevap veremiyor ({status}). Biraz sonra yeniden dene."
        )),
    }
}

/// Nobody else on this computer may read it.
fn keep(file: &Path, key: &str) -> Result<()> {
    let folder = file.parent().context("klasör yok")?;
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let draft = file.with_extension("new");
    let _ = fs::remove_file(&draft);
    let mut options = OpenOptions::new();
    let mut written = options
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&draft)?;
    writeln!(written, "{key}")?;
    fs::rename(draft, file)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forgives_what_is_copied_along() {
        assert_eq!(clean(" \"AIza-abc_123\"\n"), Ok("AIza-abc_123".to_owned()));
        assert_eq!(clean("  \n"), Err(EMPTY));
        for wrong in ["https://aistudio.google.com/apikey", "anahtarım bu", "AIza"] {
            assert_eq!(clean(wrong), Err(NOT_A_KEY), "{wrong}");
        }
    }

    #[test]
    fn says_what_is_wrong_with_a_key() {
        assert_eq!(judge(StatusCode::OK), Ok(()));
        assert_eq!(judge(StatusCode::BAD_REQUEST), Err(REFUSED.to_owned()));
        assert_eq!(judge(StatusCode::TOO_MANY_REQUESTS), Err(BUSY.to_owned()));
        assert!(judge(StatusCode::BAD_GATEWAY).unwrap_err().contains("502"));
    }
}
