//! Changes parts of a picture. The model takes what it reads in our own bubble
//! for something on the screen, so it gets to see what is behind it instead.

use std::ops::Range;

use anyhow::{Result, anyhow, ensure};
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

/// Covers areas, which are given in fractions of the picture.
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

/// Puts a sharper picture, a PNG, over the part of this one that it shows.
pub async fn paste(jpeg: Vec<u8>, png: Vec<u8>, area: Rect) -> Vec<u8> {
    change(jpeg, move |pixels, size| {
        let patch = Patch::read(&png)?;
        let (columns, lines) = (across(area, size), down(area, size));
        for (at, line) in lines.clone().enumerate() {
            let row = (line * size.0 + columns.start) * 3..(line * size.0 + columns.end) * 3;
            let row = pixels[row].as_chunks_mut::<3>().0;
            for (along, pixel) in row.iter_mut().enumerate() {
                *pixel = patch
                    .average((along, at), (columns.len(), lines.len()))
                    .map(as_streamed);
            }
        }
        Ok(())
    })
    .await
}

async fn fill(jpeg: Vec<u8>, areas: Vec<Rect>, color: [u8; 3]) -> Vec<u8> {
    let is_inside = |area: &Rect| {
        area.x < 1.0 && area.y < 1.0 && area.x + area.width > 0.0 && area.y + area.height > 0.0
    };
    if !areas.iter().any(is_inside) {
        return jpeg;
    }
    change(jpeg, move |pixels, size| {
        for area in &areas {
            let columns = across(*area, size);
            for line in down(*area, size) {
                let row = (line * size.0 + columns.start) * 3..(line * size.0 + columns.end) * 3;
                pixels[row].as_chunks_mut().0.fill(color);
            }
        }
        Ok(())
    })
    .await
}

type Size = (usize, usize);

/// Pictures of the stream go from dark grey to light grey, like video does.
fn as_streamed(value: u8) -> u8 {
    (16 + usize::from(value) * 219 / 255) as u8
}

/// The picture stays as it is when it cannot be changed: seeing too much is
/// better than seeing nothing.
async fn change(
    jpeg: Vec<u8>,
    paint: impl FnOnce(&mut [u8], Size) -> Result<()> + Send + 'static,
) -> Vec<u8> {
    let work = tokio::task::spawn_blocking(move || {
        repaint(&jpeg, paint).unwrap_or_else(|error| {
            tracing::warn!("cannot change the picture: {error:#}");
            jpeg
        })
    });
    work.await.unwrap_or_default()
}

fn repaint(jpeg: &[u8], paint: impl FnOnce(&mut [u8], Size) -> Result<()>) -> Result<Vec<u8>> {
    let mut decoder = JpegDecoder::new(ZCursor::new(jpeg));
    let mut pixels = decoder.decode().map_err(|error| anyhow!("{error:?}"))?;
    let (width, height) = decoder.dimensions().ok_or_else(|| anyhow!("no size"))?;
    ensure!(pixels.len() == width * height * 3, "not a colour picture");
    paint(&mut pixels, (width, height))?;
    let mut painted = Vec::with_capacity(jpeg.len() * 2);
    let mut encoder = Encoder::new(&mut painted, QUALITY);
    encoder.set_sampling_factor(SamplingFactor::F_2_2);
    encoder.encode(&pixels, width as u16, height as u16, ColorType::Rgb)?;
    Ok(painted)
}

fn across(area: Rect, (width, _): Size) -> Range<usize> {
    part(area.x, area.width, width)
}

fn down(area: Rect, (_, height): Size) -> Range<usize> {
    part(area.y, area.height, height)
}

fn part(start: f64, length: f64, full: usize) -> Range<usize> {
    let at = |place: f64| (place * full as f64).round().clamp(0.0, full as f64) as usize;
    at(start)..at(start + length)
}

struct Patch {
    pixels: Vec<u8>,
    size: Size,
    channels: usize,
}

impl Patch {
    fn read(png: &[u8]) -> Result<Self> {
        let mut reader = png::Decoder::new(std::io::Cursor::new(png)).read_info()?;
        let mut pixels = vec![0; reader.output_buffer_size().unwrap_or_default()];
        let info = reader.next_frame(&mut pixels)?;
        let channels = info.color_type.samples();
        ensure!(
            info.bit_depth == png::BitDepth::Eight && channels >= 3,
            "not a colour picture"
        );
        Ok(Self {
            pixels,
            size: (info.width as usize, info.height as usize),
            channels,
        })
    }

    /// The colour of a pixel when all of this is shrunk to another size.
    fn average(&self, (x, y): Size, (width, height): Size) -> [u8; 3] {
        let covered = |at: usize, shrunk: usize, full: usize| {
            let start = (at * full / shrunk).min(full - 1);
            start..((at + 1) * full).div_ceil(shrunk).clamp(start + 1, full)
        };
        let columns = covered(x, width, self.size.0);
        let lines = covered(y, height, self.size.1);
        let count = columns.len() * lines.len();
        let mut sum = [0; 3];
        for line in lines {
            for column in columns.clone() {
                let at = (line * self.size.0 + column) * self.channels;
                for (sum, value) in sum.iter_mut().zip(&self.pixels[at..]) {
                    *sum += usize::from(*value);
                }
            }
        }
        sum.map(|sum| (sum / count) as u8)
    }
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

    #[tokio::test]
    async fn paints_only_where_it_should() {
        let area = Rect {
            x: 0.5,
            y: -0.5,
            width: 1.0,
            height: 1.0,
        };
        let painted = paint_over(white(64, 32), vec![area]).await;
        assert!(red(&painted, 48, 4) < 90, "the corner is covered");
        assert!(red(&painted, 8, 4) > 240 && red(&painted, 48, 28) > 240);
    }

    #[tokio::test]
    async fn pastes_a_larger_picture_to_its_size() {
        // Twice as large as its place, black on the left and white on the right.
        let mut png = Vec::new();
        let mut encoder = png::Encoder::new(&mut png, 64, 64);
        encoder.set_color(png::ColorType::Rgba);
        let row: Vec<u8> = (0..64)
            .flat_map(|x| [if x < 32 { 0 } else { 255 }; 4])
            .collect();
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&row.repeat(64)).unwrap();
        writer.finish().unwrap();
        let area = Rect {
            x: 0.5,
            y: 0.0,
            width: 0.5,
            height: 1.0,
        };
        let pasted = paste(white(64, 32), png.clone(), area).await;
        assert!(red(&pasted, 38, 16) < 40, "its left half");
        assert!(red(&pasted, 58, 16) > 210 && red(&pasted, 8, 16) > 240);
        let same = paste(white(64, 32), b"no picture".to_vec(), area).await;
        assert_eq!(same, white(64, 32));
    }

    fn red(jpeg: &[u8], x: usize, y: usize) -> u8 {
        let mut decoder = JpegDecoder::new(ZCursor::new(jpeg));
        let pixels = decoder.decode().unwrap();
        pixels[(y * 64 + x) * 3]
    }
}
