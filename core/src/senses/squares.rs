//! Pictures as a grid of squares, for telling which of them have changed.

use anyhow::{Context, Result, anyhow, ensure};
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;

use crate::browser::Rect;

/// Pictures are compared in squares of this size, as they are encoded.
const SIDE: usize = 16;
/// A pixel this much lighter or darker has changed.
const VISIBLE: u8 = 12;

/// How light each pixel of a picture is.
pub struct Light {
    pixels: Vec<u8>,
    width: usize,
    height: usize,
}

impl Light {
    pub fn read(jpeg: &[u8]) -> Result<Self> {
        let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::Luma);
        let mut decoder = JpegDecoder::new_with_options(ZCursor::new(jpeg), options);
        let pixels = decoder.decode().map_err(|error| anyhow!("{error:?}"))?;
        let (width, height) = decoder.dimensions().context("no size")?;
        ensure!(pixels.len() == width * height, "not one value a pixel");
        Ok(Self {
            pixels,
            width,
            height,
        })
    }

    /// The squares that look different in another picture. All of them do when
    /// that has another size.
    pub fn changes(&self, other: &Self) -> Squares {
        let mut squares = Squares::none(self.width, self.height);
        if self.pixels.len() != other.pixels.len() || self.width != other.width {
            squares.marked.fill(true);
            return squares;
        }
        let rows = self.pixels.chunks(self.width);
        for (y, (row, other)) in rows.zip(other.pixels.chunks(self.width)).enumerate() {
            let from = y / SIDE * squares.columns;
            // Most rows are the same, and comparing whole ones is fastest.
            if row == other {
                continue;
            }
            for (x, (a, b)) in row.chunks(SIDE).zip(other.chunks(SIDE)).enumerate() {
                let mut pixels = a.iter().zip(b);
                squares.marked[from + x] |= pixels.any(|(a, b)| a.abs_diff(*b) > VISIBLE);
            }
        }
        squares
    }
}

/// Some of the squares of a picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Squares {
    marked: Vec<bool>,
    columns: usize,
    rows: usize,
    width: usize,
    height: usize,
}

impl Squares {
    fn none(width: usize, height: usize) -> Self {
        let (columns, rows) = (width.div_ceil(SIDE), height.div_ceil(SIDE));
        Self {
            marked: vec![false; columns * rows],
            columns,
            rows,
            width,
            height,
        }
    }

    /// Those that are in at least `times` of several, or nothing for no squares.
    pub fn often(all: &[Self], times: usize) -> Option<Self> {
        let mut often = all.first()?.clone();
        for (at, marked) in often.marked.iter_mut().enumerate() {
            let is_marked = |it: &&Self| it.marked.get(at).is_some_and(|it| *it);
            *marked = all.iter().filter(is_marked).count() >= times;
        }
        Some(often)
    }

    pub fn count(&self) -> usize {
        self.marked.iter().filter(|it| **it).count()
    }

    pub fn remove(&mut self, other: &Self) {
        for (mine, theirs) in self.marked.iter_mut().zip(&other.marked) {
            *mine &= !theirs;
        }
    }

    /// Takes out every square that an area touches. Areas are given in
    /// fractions of the picture.
    pub fn remove_area(&mut self, area: Rect) {
        self.set_area(area, false);
    }

    /// Keeps only the squares that an area touches.
    pub fn keep_area(&mut self, area: Rect) {
        let mut others = self.clone();
        others.set_area(area, false);
        self.remove(&others);
    }

    fn set_area(&mut self, area: Rect, is_marked: bool) {
        let along = |start: f64, length: f64, pixels: usize, squares: usize| {
            let at = |place: f64| (place * pixels as f64 / SIDE as f64).clamp(0.0, squares as f64);
            at(start).floor() as usize..at(start + length).ceil() as usize
        };
        let columns = along(area.x, area.width, self.width, self.columns);
        for row in along(area.y, area.height, self.height, self.rows) {
            let from = row * self.columns;
            self.marked[from + columns.start..from + columns.end].fill(is_marked);
        }
    }

    /// The same with their neighbours.
    pub fn grown(&self) -> Self {
        let mut grown = self.clone();
        for (at, _) in self.marked.iter().enumerate().filter(|(_, it)| **it) {
            let (column, row) = (at % self.columns, at / self.columns);
            for row in row.saturating_sub(1)..(row + 2).min(self.rows) {
                let from = row * self.columns;
                let columns = column.saturating_sub(1)..(column + 2).min(self.columns);
                grown.marked[from + columns.start..from + columns.end].fill(true);
            }
        }
        grown
    }

    /// Every group of at least `least` squares as a full rectangle.
    pub fn as_rectangles(&self, least: usize) -> Self {
        let mut full = self.clone();
        let mut left = self.marked.clone();
        for start in 0..left.len() {
            let mut group = Vec::new();
            let mut next = vec![start];
            while let Some(at) = next.pop() {
                if !std::mem::take(&mut left[at]) {
                    continue;
                }
                let (column, row) = (at % self.columns, at / self.columns);
                group.push((column, row));
                next.extend((column > 0).then(|| at - 1));
                next.extend((column + 1 < self.columns).then_some(at + 1));
                next.extend((row > 0).then(|| at - self.columns));
                next.extend((row + 1 < self.rows).then_some(at + self.columns));
            }
            if group.len() < least {
                continue;
            }
            let columns = group.iter().map(|(column, _)| *column);
            let (first, last) = (columns.clone().min(), columns.max());
            let rows = group.iter().map(|(_, row)| *row);
            for row in rows.clone().min().unwrap_or(0)..=rows.max().unwrap_or(0) {
                let from = row * self.columns;
                full.marked[from + first.unwrap_or(0)..=from + last.unwrap_or(0)].fill(true);
            }
        }
        full
    }

    pub fn contains(&self, (x, y): (f64, f64)) -> bool {
        let along = |place: f64, pixels: usize, squares: usize| {
            ((place * pixels as f64) as usize / SIDE).min(squares.saturating_sub(1))
        };
        let column = along(x, self.width, self.columns);
        let row = along(y, self.height, self.rows);
        self.marked
            .get(row * self.columns + column)
            .is_some_and(|it| *it)
    }
}

#[cfg(test)]
pub mod tests {
    use jpeg_encoder::{ColorType, Encoder};

    use super::*;

    /// A grey picture of 20 by 10 squares with some white squares in it.
    pub fn picture(white: &[(usize, usize)]) -> Vec<u8> {
        let (width, height) = (20 * SIDE, 10 * SIDE);
        let mut pixels = vec![90; width * height];
        for (column, row) in white {
            for y in row * SIDE..(row + 1) * SIDE {
                pixels[y * width + column * SIDE..y * width + (column + 1) * SIDE].fill(230);
            }
        }
        let mut jpeg = Vec::new();
        let encoder = Encoder::new(&mut jpeg, 90);
        let size = (width as u16, height as u16);
        encoder
            .encode(&pixels, size.0, size.1, ColorType::Luma)
            .unwrap();
        jpeg
    }

    fn changes(before: &[(usize, usize)], after: &[(usize, usize)]) -> Squares {
        let [before, after] = [before, after].map(|it| Light::read(&picture(it)).unwrap());
        before.changes(&after)
    }

    #[test]
    fn finds_what_is_different() {
        assert_eq!(changes(&[(3, 2)], &[(3, 2)]).count(), 0);
        let changed = changes(&[(3, 2)], &[(3, 2), (7, 4), (8, 4)]);
        assert_eq!(changed.count(), 2);
        assert!(changed.contains((7.5 / 20.0, 4.5 / 10.0)));
        assert!(!changed.contains((3.5 / 20.0, 2.5 / 10.0)));
    }

    #[test]
    fn leaves_out_and_keeps_areas() {
        let left_half = Rect {
            x: 0.0,
            y: 0.0,
            width: 0.5,
            height: 1.0,
        };
        let mut changed = changes(&[], &[(2, 2), (15, 2)]);
        changed.keep_area(left_half);
        assert_eq!(changed.count(), 1);
        changed.remove_area(left_half);
        assert_eq!(changed.count(), 0);
    }

    #[test]
    fn fills_in_what_moves_together() {
        // Only the rim of something changes, and a single square far away.
        let rim = [
            (4, 4),
            (5, 4),
            (6, 4),
            (6, 5),
            (6, 6),
            (5, 6),
            (4, 6),
            (4, 5),
        ];
        let mut squares = rim.to_vec();
        squares.push((15, 1));
        let full = changes(&[], &squares).as_rectangles(4);
        assert_eq!(full.count(), 9 + 1);
        assert!(full.contains((5.5 / 20.0, 5.5 / 10.0)));
        assert_eq!(changes(&[], &[(10, 5)]).grown().count(), 9);
        assert_eq!(changes(&[], &[(0, 0)]).grown().count(), 4);
    }
}
