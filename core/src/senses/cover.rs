//! Paints over parts of a picture. The model takes what it reads in our own
//! bubble for something on the screen, so it does not get to see that.

use anyhow::{Result, anyhow};
use jpeg_encoder::{ColorType, Encoder, SamplingFactor};
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::bytestream::ZCursor;

use crate::browser::Rect;

/// The same blue as the picture that covers the orb.
const BLUE: [u8; 3] = [73, 157, 232];
const RED: [u8; 3] = [230, 30, 30];
/// How large the frame is and how thick its line, as parts of the picture.
const FRAME: f64 = 0.2;
const LINE: f64 = 0.007;
const QUALITY: u8 = 88;

/// The areas are given in fractions of the picture. It stays as it is when it
/// cannot be painted on: seeing too much is better than seeing nothing.
pub async fn paint_over(jpeg: Vec<u8>, areas: Vec<Rect>) -> Vec<u8> {
    fill(jpeg, areas, BLUE).await
}

/// Draws a frame around a place, both in fractions of the picture.
pub async fn frame(jpeg: Vec<u8>, (x, y): (f64, f64)) -> Vec<u8> {
    let (left, top) = (x - FRAME / 2.0, y - FRAME / 2.0);
    let strip = |x: f64, y: f64, width: f64, height: f64| Rect {
        x,
        y,
        width,
        height,
    };
    let sides = vec![
        strip(left, top, FRAME, LINE),
        strip(left, top + FRAME - LINE, FRAME, LINE),
        strip(left, top, LINE, FRAME),
        strip(left + FRAME - LINE, top, LINE, FRAME),
    ];
    fill(jpeg, sides, RED).await
}

async fn fill(jpeg: Vec<u8>, areas: Vec<Rect>, color: [u8; 3]) -> Vec<u8> {
    let is_inside = |area: &Rect| {
        area.x < 1.0 && area.y < 1.0 && area.x + area.width > 0.0 && area.y + area.height > 0.0
    };
    if !areas.iter().any(is_inside) {
        return jpeg;
    }
    let work = tokio::task::spawn_blocking(move || match paint(&jpeg, &areas, color) {
        Ok(painted) => painted,
        Err(error) => {
            tracing::warn!("cannot paint over the bubble: {error:#}");
            jpeg
        }
    });
    work.await.unwrap_or_default()
}

fn paint(jpeg: &[u8], areas: &[Rect], color: [u8; 3]) -> Result<Vec<u8>> {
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
            pixels[row].as_chunks_mut().0.fill(color);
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

    fn white(width: u16, height: u16) -> Vec<u8> {
        let mut white = Vec::new();
        let encoder = Encoder::new(&mut white, 90);
        let pixels = vec![255; usize::from(width) * usize::from(height) * 3];
        encoder
            .encode(&pixels, width, height, ColorType::Rgb)
            .unwrap();
        white
    }

    #[tokio::test]
    async fn frames_a_place_without_hiding_it() {
        let framed = frame(white(960, 960), (0.5, 0.25)).await;
        let mut decoder = JpegDecoder::new(ZCursor::new(&framed[..]));
        let pixels = decoder.decode().unwrap();
        let green = |x: usize, y: usize| pixels[(y * 960 + x) * 3 + 1];
        assert!(green(480, 240) > 240, "the target can be seen");
        assert!(
            green(480, 240 - 93) < 90 && green(480 + 93, 240) < 90,
            "the frame is there"
        );
    }

    #[test]
    fn paints_only_where_it_should() {
        let white = white(64, 32);
        let area = Rect {
            x: 0.5,
            y: -0.5,
            width: 1.0,
            height: 1.0,
        };
        let painted = paint(&white, &[area], BLUE).unwrap();
        let mut decoder = JpegDecoder::new(ZCursor::new(&painted[..]));
        let pixels = decoder.decode().unwrap();
        let red = |x: usize, y: usize| pixels[(y * 64 + x) * 3];
        assert!(red(8, 8) > 240 && red(56, 28) > 240, "left and below stay");
        assert!(red(56, 6) < 100, "the top right corner is covered");
    }
}
