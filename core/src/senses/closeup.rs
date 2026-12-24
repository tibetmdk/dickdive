//! Enlarges a part of the screen, so that small things can be aimed at.

use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use tokio::io::AsyncWriteExt;
use tokio::process::Command;
use tokio::time::timeout;

/// Wide enough for the model to see every pixel of the original.
const WIDTH: u32 = 1280;
const PATIENCE: Duration = Duration::from_secs(2);

/// Turns a small PNG into a large JPEG.
pub async fn enlarge(png: &[u8]) -> Result<Vec<u8>> {
    let pipeline = format!(
        "fdsrc fd=0 ! pngdec ! videoconvertscale add-borders=false \
         ! video/x-raw,format=I420,width={WIDTH},pixel-aspect-ratio=1/1 \
         ! jpegenc quality=88 ! fdsink fd=1"
    );
    let mut enlarger = Command::new("gst-launch-1.0")
        .arg("-q")
        .args(pipeline.split_whitespace())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .context("gst-launch-1.0 çalıştırılamadı")?;
    let mut input = enlarger.stdin.take().context("görüntü büyütülemedi")?;
    input.write_all(png).await?;
    drop(input);
    let output = timeout(PATIENCE, enlarger.wait_with_output()).await??;
    ensure!(!output.stdout.is_empty(), "görüntü büyütülemedi");
    Ok(output.stdout)
}
