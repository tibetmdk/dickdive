//! What the person has set up.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};

/// Reads the model's API key. It lives outside the project on purpose.
pub fn model_key() -> Result<String> {
    read_key(&model_key_file()?)
}

/// The same for the judge, which is not needed.
pub fn judge_key() -> Result<String> {
    read_key(&judge_key_file()?)
}

pub fn model_key_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("gemini.key"))
}

pub fn judge_key_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("jev.key"))
}

fn read_key(path: &Path) -> Result<String> {
    let key = std::fs::read_to_string(path)
        .with_context(|| format!("API anahtarı okunamadı: {}", path.display()))?;
    let key = key.trim().to_owned();
    ensure!(!key.is_empty(), "API anahtarı boş: {}", path.display());
    Ok(key)
}

/// Finds the Codex program. Programs opened from the app menu do not see the
/// folders a terminal adds, so the usual ones are searched as well.
pub fn codex_program() -> Option<PathBuf> {
    if let Some(program) = std::env::var_os("DICKDIVE_CODEX") {
        return Some(PathBuf::from(program)).filter(|program| program.is_file());
    }
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let mut folders: Vec<PathBuf> =
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
    folders.push(home.join(".local/bin"));
    let versions = std::fs::read_dir(home.join(".nvm/versions/node"));
    folders.extend(
        versions
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path().join("bin")),
    );
    folders
        .into_iter()
        .map(|folder| folder.join("codex"))
        .find(|program| program.is_file())
}

/// Names of the tool servers set up in Codex, so that they can be switched off.
pub fn codex_tool_servers() -> Vec<String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let config = std::fs::read_to_string(home.join(".codex/config.toml")).unwrap_or_default();
    tool_servers(&config)
}

fn tool_servers(config: &str) -> Vec<String> {
    let mut names: Vec<String> = config
        .lines()
        .filter_map(|line| line.trim().strip_prefix("[mcp_servers.")?.strip_suffix(']'))
        .filter(|name| !name.contains('.'))
        .map(str::to_owned)
        .collect();
    names.dedup();
    names
}

/// A folder with nothing in it, for programs that look around where they start.
pub fn empty_dir() -> Result<PathBuf> {
    let base = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    let dir = PathBuf::from(base).join("dickdive/empty");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// The program that listens. It is installed next to this one.
pub fn voice_program() -> Result<PathBuf> {
    Ok(std::env::current_exe()?.with_file_name("dickdive-voice"))
}

/// Files the speech recogniser needs. `install.sh` downloads them.
pub struct VoiceModels {
    pub speech: PathBuf,
    pub detector: PathBuf,
}

pub fn voice_models() -> Result<VoiceModels> {
    let folder = data_dir()?.join("models");
    Ok(VoiceModels {
        speech: folder.join("whisper.bin"),
        detector: folder.join("voice-detector.bin"),
    })
}

/// The person may have left that out.
pub fn has_dictation() -> bool {
    voice_models().is_ok_and(|it| it.speech.is_file() && it.detector.is_file())
}

/// The window that leads through the setup. `install.sh` puts it there.
pub fn setup_window() -> Result<PathBuf> {
    Ok(data_dir()?.join("setup/main.js"))
}

/// Where learned habits are kept.
pub fn habits_file() -> Result<PathBuf> {
    Ok(state_dir()?.join("habits.json"))
}

/// Where it is kept what happened during the last days.
pub fn journal_dir() -> Result<PathBuf> {
    Ok(state_dir()?.join("journal"))
}

/// Lets tests talk to a stand-in instead of the real model.
pub fn model_url() -> Option<String> {
    std::env::var("DICKDIVE_MODEL_URL").ok()
}

/// The same for the model that watches the screen.
pub fn live_url() -> Option<String> {
    std::env::var("DICKDIVE_LIVE_URL").ok()
}

/// The same for the judge.
pub fn judge_url() -> Option<String> {
    std::env::var("DICKDIVE_JUDGE_URL").ok()
}

/// Whether some model was replaced for a test.
pub fn has_stand_in() -> bool {
    live_url().is_some() || model_url().is_some() || std::env::var_os("DICKDIVE_CODEX").is_some()
}

/// Whether the screen is watched. Tests of the older way have a stand-in for
/// that alone.
pub fn uses_live() -> bool {
    live_url().is_some() || model_url().is_none()
}

fn config_dir() -> Result<PathBuf> {
    folder("XDG_CONFIG_HOME", ".config")
}

fn data_dir() -> Result<PathBuf> {
    folder("XDG_DATA_HOME", ".local/share")
}

fn state_dir() -> Result<PathBuf> {
    folder("XDG_STATE_HOME", ".local/state")
}

/// Our part of one of the standard folders.
fn folder(variable: &str, default: &str) -> Result<PathBuf> {
    let base = std::env::var_os(variable)
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(default)))
        .context("ev klasörü bulunamadı")?;
    Ok(base.join("dickdive"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_tool_servers_of_codex() {
        let config = "model = \"x\"\n[mcp_servers.node_repl]\ncommand = \"y\"\n[mcp_servers.node_repl.env]\nA = \"b\"\n[plugins.z]";
        assert_eq!(tool_servers(config), ["node_repl"]);
    }
}
