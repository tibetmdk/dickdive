//! What the person has set up.

use std::path::PathBuf;

use anyhow::{Context, Result, ensure};

/// Reads the model's API key. It lives outside the project on purpose.
pub fn model_key() -> Result<String> {
    let path = config_dir()?.join("gemini.key");
    let key = std::fs::read_to_string(&path)
        .with_context(|| format!("API anahtarı okunamadı: {}", path.display()))?;
    let key = key.trim().to_owned();
    ensure!(!key.is_empty(), "API anahtarı boş: {}", path.display());
    Ok(key)
}

/// Lets tests talk to a stand-in instead of the real model.
pub fn model_url() -> Option<String> {
    std::env::var("DICKDIVE_MODEL_URL").ok()
}

fn config_dir() -> Result<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))
        .context("ev klasörü bulunamadı")?;
    Ok(base.join("dickdive"))
}
