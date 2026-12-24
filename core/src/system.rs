//! Changes settings of the desktop directly, which is faster and surer than
//! finding them in a menu.

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use tokio::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Setting {
    Volume,
    Microphone,
    DarkMode,
    NightLight,
    DoNotDisturb,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Change {
    /// In percent.
    To(f64),
    By(f64),
    Switch(bool),
}

impl Change {
    pub fn read(text: &str) -> Result<Self> {
        let text = text.trim().to_lowercase();
        match text.as_str() {
            "on" | "aç" | "true" => return Ok(Self::Switch(true)),
            "off" | "kapat" | "false" => return Ok(Self::Switch(false)),
            _ => {}
        }
        let number: f64 = text
            .replace('%', "")
            .trim()
            .parse()
            .context("value 0 ile 100 arasında bir sayı, +10, -10, on ya da off olmalı")?;
        ensure!(number.abs() <= 100.0, "value en çok 100 olabilir");
        Ok(match text.starts_with(['+', '-']) {
            true => Self::By(number),
            false => Self::To(number),
        })
    }
}

impl Setting {
    /// What the person calls it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Volume => "Ses",
            Self::Microphone => "Mikrofon",
            Self::DarkMode => "Karanlık mod",
            Self::NightLight => "Gece ışığı",
            Self::DoNotDisturb => "Rahatsız etme",
        }
    }

    /// Returns how the setting is afterwards, read back from the system.
    pub async fn change(self, change: Change) -> Result<String> {
        let state = match self {
            Self::Volume => change_sound("@DEFAULT_AUDIO_SINK@", change).await?,
            Self::Microphone => change_sound("@DEFAULT_AUDIO_SOURCE@", change).await?,
            Self::DarkMode => {
                let key = ("org.gnome.desktop.interface", "color-scheme");
                switch(key, change, ("prefer-dark", "default")).await?
            }
            Self::NightLight => {
                let schema = "org.gnome.settings-daemon.plugins.color";
                switch((schema, "night-light-enabled"), change, ("true", "false")).await?
            }
            Self::DoNotDisturb => {
                // The system asks the other way round: whether to show banners.
                let key = ("org.gnome.desktop.notifications", "show-banners");
                switch(key, change, ("false", "true")).await?
            }
        };
        Ok(format!("{}: {state}", self.name()))
    }
}

async fn change_sound(device: &str, change: Change) -> Result<String> {
    if !matches!(change, Change::Switch(false)) {
        // Whoever wants it louder wants to hear it.
        run("wpctl", &["set-mute", device, "0"]).await?;
    }
    match change {
        Change::Switch(true) => {}
        Change::Switch(false) => {
            run("wpctl", &["set-mute", device, "1"]).await?;
        }
        Change::To(percent) => {
            let volume = format!("{}%", percent.max(0.0));
            run("wpctl", &["set-volume", device, &volume]).await?;
        }
        Change::By(percent) => {
            let sign = if percent < 0.0 { '-' } else { '+' };
            let step = format!("{}%{sign}", percent.abs());
            run("wpctl", &["set-volume", "--limit", "1.0", device, &step]).await?;
        }
    }
    let state = run("wpctl", &["get-volume", device]).await?;
    describe_volume(&state).context("ses düzeyi okunamadı")
}

/// Reads "Volume: 0.82 [MUTED]".
fn describe_volume(state: &str) -> Option<String> {
    let volume: f64 = state.split_whitespace().nth(1)?.parse().ok()?;
    let muted = if state.contains("MUTED") {
        ", kapalı"
    } else {
        ""
    };
    Some(format!("%{:.0}{muted}", volume * 100.0))
}

async fn switch(
    (schema, key): (&str, &str),
    change: Change,
    (on, off): (&str, &str),
) -> Result<String> {
    let Change::Switch(is_on) = change else {
        bail!("bu ayar yalnızca on ya da off olur");
    };
    run(
        "gsettings",
        &["set", schema, key, if is_on { on } else { off }],
    )
    .await?;
    let now = run("gsettings", &["get", schema, key]).await?;
    let is_on = now.trim().trim_matches('\'') == on;
    Ok(if is_on { "açık" } else { "kapalı" }.to_owned())
}

async fn run(program: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .await
        .with_context(|| format!("{program} çalıştırılamadı"))?;
    let reason = String::from_utf8_lossy(&output.stderr);
    ensure!(
        output.status.success(),
        "ayar değiştirilemedi: {}",
        reason.trim()
    );
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_changes() {
        assert_eq!(Change::read("100").unwrap(), Change::To(100.0));
        assert_eq!(Change::read("%40").unwrap(), Change::To(40.0));
        assert_eq!(Change::read("-10").unwrap(), Change::By(-10.0));
        assert_eq!(Change::read("+5%").unwrap(), Change::By(5.0));
        assert_eq!(Change::read("off").unwrap(), Change::Switch(false));
        assert!(Change::read("150").is_err());
        assert!(Change::read("çok").is_err());
    }

    #[test]
    fn describes_the_volume() {
        assert_eq!(describe_volume("Volume: 0.82\n").unwrap(), "%82");
        assert_eq!(
            describe_volume("Volume: 1.00 [MUTED]\n").unwrap(),
            "%100, kapalı"
        );
    }
}
