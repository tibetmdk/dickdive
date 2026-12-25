//! Reads what the model wants to have framed or drawn.

use anyhow::{Context, Result, ensure};
use kurbo::BezPath;
use serde::Deserialize;

use super::deed::{Deed, Part};
use super::reading::{parse, point};
use super::wire::Call;
use crate::browser::Rect;

/// The four sides say by themselves what they mean. Asked for a place and a size,
/// the model gave the middle where a corner was expected.
#[derive(Deserialize)]
struct Sides {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

#[derive(Deserialize)]
struct Frame {
    #[serde(default)]
    what: String,
    #[serde(default)]
    note: String,
}

#[derive(Deserialize)]
struct Sketch {
    what: String,
    parts: Vec<Outline>,
}

#[derive(Deserialize)]
struct Outline {
    name: String,
    path: String,
}

pub fn read_frame(call: &Call) -> Result<Deed> {
    let Frame { what, note } = parse(&call.args)?;
    Ok(Deed::Frame {
        area: area(call)?,
        what,
        note,
    })
}

pub fn read_sketch(call: &Call) -> Result<Deed> {
    let Sketch { what, parts } = parse(&call.args)?;
    ensure!(!parts.is_empty(), "çizilecek parça yok");
    Ok(Deed::Sketch {
        area: area(call)?,
        what,
        parts: parts.into_iter().map(read_part).collect::<Result<_>>()?,
    })
}

fn read_part(Outline { name, path }: Outline) -> Result<Part> {
    let outline = BezPath::from_svg(&path)
        .with_context(|| format!("“{name}” parçasının path'i geçerli bir SVG yolu değil"))?;
    ensure!(outline.is_finite(), "“{name}” parçasında geçersiz sayı var");
    Ok(Part { name, outline })
}

fn area(call: &Call) -> Result<Rect> {
    let sides: Sides = parse(&call.args)?;
    let (left, top) = point(sides.left, sides.top)?;
    let (right, bottom) = point(sides.right, sides.bottom)?;
    ensure!(
        left < right && top < bottom,
        "left right'tan, top bottom'dan küçük olmalı"
    );
    Ok(Rect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn call(args: Value) -> Call {
        let (id, name) = (String::new(), String::new());
        Call { id, name, args }
    }

    #[test]
    fn reads_the_sides_of_a_frame() {
        let sides = json!({ "left": 100, "top": 200, "right": 350, "bottom": 300, "what": "Ara" });
        let Deed::Frame { area, what, note } = read_frame(&call(sides)).unwrap() else {
            panic!("no frame");
        };
        assert_eq!((area.x, area.y), (0.1, 0.2));
        assert!((area.width - 0.25).abs() < 1e-9 && (area.height - 0.1).abs() < 1e-9);
        assert_eq!((what.as_str(), note.as_str()), ("Ara", ""));
        let turned = json!({ "left": 350, "top": 200, "right": 100, "bottom": 300 });
        assert!(read_frame(&call(turned)).is_err());
    }

    #[test]
    fn tells_which_part_cannot_be_drawn() {
        let sketch = |path: &str| {
            let parts = json!([{ "name": "gövde", "path": path }]);
            read_sketch(&call(
                json!({ "left": 0, "top": 0, "right": 9, "bottom": 9, "what": "roket", "parts": parts }),
            ))
        };
        assert!(sketch("M400 300 C400 100 600 100 600 300 Z").is_ok());
        assert!(sketch("daire").unwrap_err().to_string().contains("gövde"));
    }
}
