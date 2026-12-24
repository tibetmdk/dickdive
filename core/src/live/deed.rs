//! What the model wants done on the screen.

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::wire::Call;

/// Places are counted in thousandths of the screen.
const FULL: f64 = 1000.0;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Button {
    Left,
    Middle,
    Right,
}

/// A place or a size, as fractions of the screen.
pub type Point = (f64, f64);

#[derive(Debug, Clone, PartialEq)]
pub enum Deed {
    Click {
        at: Point,
        what: String,
        button: Button,
        times: u32,
    },
    Drag {
        from: Point,
        to: Point,
        what: String,
    },
    Scroll {
        at: Point,
        down: bool,
        steps: u32,
    },
    Type {
        text: String,
    },
    Press {
        keys: Vec<String>,
        effect: String,
    },
    OpenApp {
        name: String,
    },
    OpenAddress {
        address: String,
    },
    Draw {
        at: Point,
        size: Point,
        note: String,
    },
    Wait {
        seconds: f64,
    },
    /// The request is done, or answered.
    Finish {
        answer: String,
    },
}

#[derive(Deserialize)]
struct At {
    x: f64,
    y: f64,
}

#[derive(Deserialize)]
struct Click {
    what: String,
    button: Option<Button>,
    times: Option<u32>,
}

#[derive(Deserialize)]
struct Drag {
    from_x: f64,
    from_y: f64,
    to_x: f64,
    to_y: f64,
    what: String,
}

#[derive(Deserialize)]
struct Scroll {
    direction: String,
    steps: Option<u32>,
}

#[derive(Deserialize)]
struct Press {
    keys: String,
    effect: String,
}

#[derive(Deserialize)]
struct Draw {
    width: f64,
    height: f64,
    note: String,
}

impl Deed {
    pub fn read(call: &Call) -> Result<Self> {
        let args = &call.args;
        Ok(match call.name.as_str() {
            "click" => {
                let Click {
                    what,
                    button,
                    times,
                } = parse(args)?;
                let button = button.unwrap_or(Button::Left);
                let times = times.unwrap_or(1).clamp(1, 3);
                Self::Click {
                    at: place(args)?,
                    what,
                    button,
                    times,
                }
            }
            "drag" => {
                let Drag {
                    from_x,
                    from_y,
                    to_x,
                    to_y,
                    what,
                } = parse(args)?;
                Self::Drag {
                    from: point(from_x, from_y)?,
                    to: point(to_x, to_y)?,
                    what,
                }
            }
            "scroll" => {
                let Scroll { direction, steps } = parse(args)?;
                let steps = steps.unwrap_or(5).clamp(1, 30);
                Self::Scroll {
                    at: place(args)?,
                    down: direction != "up",
                    steps,
                }
            }
            "type_text" => Self::Type {
                text: word(args, "text")?,
            },
            "press_keys" => {
                let Press { keys, effect } = parse(args)?;
                let keys = keys
                    .split('+')
                    .map(|key| key.trim().to_lowercase())
                    .collect();
                Self::Press { keys, effect }
            }
            "open_app" => Self::OpenApp {
                name: word(args, "name")?,
            },
            "open_address" => Self::OpenAddress {
                address: word(args, "url")?,
            },
            "draw" => {
                let Draw {
                    width,
                    height,
                    note,
                } = parse(args)?;
                Self::Draw {
                    at: place(args)?,
                    size: point(width, height)?,
                    note,
                }
            }
            "wait" => {
                let seconds = args["seconds"].as_f64().unwrap_or(1.0).clamp(0.2, 10.0);
                Self::Wait { seconds }
            }
            "finish" => Self::Finish {
                answer: word(args, "answer")?,
            },
            other => bail!("{other} diye bir araç yok"),
        })
    }
}

fn parse<T: DeserializeOwned>(args: &Value) -> Result<T> {
    serde_json::from_value(args.clone()).context("eksik ya da hatalı bilgi")
}

fn word(args: &Value, name: &str) -> Result<String> {
    let text = args[name].as_str();
    Ok(text.with_context(|| format!("{name} eksik"))?.to_owned())
}

fn place(args: &Value) -> Result<Point> {
    let At { x, y } = parse(args)?;
    point(x, y)
}

fn point(x: f64, y: f64) -> Result<Point> {
    let inside = 0.0..=FULL;
    if !inside.contains(&x) || !inside.contains(&y) {
        bail!("yer ekranın dışında, 0 ile 1000 arasında ver");
    }
    Ok((x / FULL, y / FULL))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn read(name: &str, args: Value) -> Result<Deed> {
        Deed::read(&Call {
            id: String::new(),
            name: name.to_owned(),
            args,
        })
    }

    #[test]
    fn reads_a_click_with_its_defaults() {
        let click = read("click", json!({ "x": 500, "y": 250, "what": "Ara" })).unwrap();
        let expected = Deed::Click {
            at: (0.5, 0.25),
            what: "Ara".into(),
            button: Button::Left,
            times: 1,
        };
        assert_eq!(click, expected);
    }

    #[test]
    fn refuses_places_off_the_screen() {
        assert!(read("click", json!({ "x": 1500, "y": 5, "what": "Ara" })).is_err());
    }

    #[test]
    fn splits_key_combinations() {
        let press = read(
            "press_keys",
            json!({ "keys": "Ctrl + L", "effect": "adres" }),
        )
        .unwrap();
        assert!(matches!(press, Deed::Press { keys, .. } if keys == ["ctrl", "l"]));
    }
}
