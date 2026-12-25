//! Enlarges a part of the screen, so that small things can be aimed at.

use std::io::Cursor;
use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use tokio::io::AsyncWriteExt;
use tokio::process::Command;
use tokio::time::timeout;

/// Wide enough for the model to see every pixel of the original.
const WIDTH: u32 = 960;
const PATIENCE: Duration = Duration::from_secs(2);

/// Whether two PNGs show the same. Their bytes never are, for each of them says
/// when it was made.
pub fn is_same(one: &[u8], other: &[u8]) -> Result<bool> {
    Ok(pixels(one)? == pixels(other)?)
}

fn pixels(png: &[u8]) -> Result<Vec<u8>> {
    let mut reader = png::Decoder::new(Cursor::new(png)).read_info()?;
    let size = reader.output_buffer_size().context("görüntü çok büyük")?;
    let mut pixels = vec![0; size];
    reader.next_frame(&mut pixels)?;
    Ok(pixels)
}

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
