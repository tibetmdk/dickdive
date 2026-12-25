//! Paints over parts of a picture. The model takes what it reads in our own
//! bubble for something on the screen, so it does not get to see that.

use anyhow::{Result, anyhow};
use jpeg_encoder::{ColorType, Encoder, SamplingFactor};
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::bytestream::ZCursor;

use crate::browser::Rect;

/// The same blue as the picture that covers the orb.
const BLUE: [u8; 3] = [73, 157, 232];
const QUALITY: u8 = 88;

/// The areas are given in fractions of the picture. It stays as it is when it
/// cannot be painted on: seeing too much is better than seeing nothing.
pub async fn paint_over(jpeg: Vec<u8>, areas: Vec<Rect>) -> Vec<u8> {
    let is_inside = |area: &Rect| {
        area.x < 1.0 && area.y < 1.0 && area.x + area.width > 0.0 && area.y + area.height > 0.0
    };
    if !areas.iter().any(is_inside) {
        return jpeg;
    }
    let work = tokio::task::spawn_blocking(move || match paint(&jpeg, &areas) {
        Ok(painted) => painted,
        Err(error) => {
            tracing::warn!("cannot paint over the bubble: {error:#}");
            jpeg
        }
    });
    work.await.unwrap_or_default()
}

fn paint(jpeg: &[u8], areas: &[Rect]) -> Result<Vec<u8>> {
    let mut decoder = JpegDecoder::new(ZCursor::new(jpeg));
    let mut pixels = decoder.decode().map_err(|error| anyhow!("{error:?}"))?;
    let (width, height) = decoder.dimensions().ok_or_else(|| anyhow!("no size"))?;
    anyhow::ensure!(pixels.len() == width * height * 3, "not a colour picture");
    for area in areas {
        let along = |start: f64, length: f64, full: usize| {
            let at = |place: f64| (place * full as f64).round().clamp(0.0, full as f64) as usize;
            at(start)..at(start + length)
        };
        let columns = along(area.x, area.width, width);
        for line in along(area.y, area.height, height) {
            let row = (line * width + columns.start) * 3..(line * width + columns.end) * 3;
            pixels[row].as_chunks_mut().0.fill(BLUE);
        }
    }
    let mut painted = Vec::with_capacity(jpeg.len() * 2);
    let mut encoder = Encoder::new(&mut painted, QUALITY);
    encoder.set_sampling_factor(SamplingFactor::F_2_2);
    encoder.encode(&pixels, width as u16, height as u16, ColorType::Rgb)?;
    Ok(painted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paints_only_where_it_should() {
        let mut white = Vec::new();
        let encoder = Encoder::new(&mut white, 90);
        let pixels = vec![255; 64 * 32 * 3];
        encoder.encode(&pixels, 64, 32, ColorType::Rgb).unwrap();
        let area = Rect {
            x: 0.5,
            y: -0.5,
            width: 1.0,
            height: 1.0,
        };
        let painted = paint(&white, &[area]).unwrap();
        let mut decoder = JpegDecoder::new(ZCursor::new(&painted[..]));
        let pixels = decoder.decode().unwrap();
        let red = |x: usize, y: usize| pixels[(y * 64 + x) * 3];
        assert!(red(8, 8) > 240 && red(56, 28) > 240, "left and below stay");
        assert!(red(56, 6) < 100, "the top right corner is covered");
    }
}
