//! Tells whether something happened on the screen between two pictures.

use anyhow::{Context, Result};
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;

use super::Picture;
use crate::browser::Rect;

/// The pictures are compared in squares of this size, as they are encoded.
const BLOCK: usize = 16;
/// A pixel this much lighter or darker has changed.
const VISIBLE: u8 = 12;
/// This few changed squares may be a blinking caret or where the pointer was.
const NEGLIGIBLE: usize = 4;

/// Leaves out the areas that change because of us. They are given in fractions
/// of the picture. Says yes when in doubt.
pub async fn has_changed(before: Picture, after: Picture, ours: Vec<Rect>) -> bool {
    if before == after {
        return false;
    }
    let compare = move || compare(&before, &after, &ours);
    match tokio::task::spawn_blocking(compare).await {
        Ok(Ok(changed)) => {
            tracing::debug!(changed, "squares changed");
            changed > NEGLIGIBLE
        }
        _ => true,
    }
}

/// Counts the squares that are not the same any more.
fn compare(before: &[u8], after: &[u8], ours: &[Rect]) -> Result<usize> {
    let (before, width, height) = brightness(before)?;
    let (after, ..) = brightness(after)?;
    anyhow::ensure!(before.len() == after.len(), "the pictures differ in size");
    let is_ours = |x: usize, y: usize| {
        let (left, top) = (x as f64 / width as f64, y as f64 / height as f64);
        let right = (x + BLOCK) as f64 / width as f64;
        let bottom = (y + BLOCK) as f64 / height as f64;
        ours.iter().any(|area| {
            left < area.x + area.width
                && right > area.x
                && top < area.y + area.height
                && bottom > area.y
        })
    };
    let differs = |x: usize, y: usize| {
        (y..(y + BLOCK).min(height)).any(|line| {
            let row = line * width + x..line * width + (x + BLOCK).min(width);
            let mut pixels = before[row.clone()].iter().zip(&after[row]);
            pixels.any(|(a, b)| a.abs_diff(*b) > VISIBLE)
        })
    };
    Ok((0..height)
        .step_by(BLOCK)
        .flat_map(|y| (0..width).step_by(BLOCK).map(move |x| (x, y)))
        .filter(|(x, y)| differs(*x, *y) && !is_ours(*x, *y))
        .count())
}

fn brightness(jpeg: &[u8]) -> Result<(Vec<u8>, usize, usize)> {
    let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::Luma);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(jpeg), options);
    let pixels = decoder
        .decode()
        .map_err(|error| anyhow::anyhow!("{error:?}"))?;
    let (width, height) = decoder.dimensions().context("no size")?;
    anyhow::ensure!(pixels.len() == width * height, "not one value a pixel");
    Ok((pixels, width, height))
}
