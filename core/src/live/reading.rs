//! Reads the calls of the model.

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::deed::{Button, Deed, Point, Side, Which};
use super::drawing::{read_frame, read_sketch};
use super::wire::Call;
use crate::browser::MediaCommand;
use crate::system::{Change, Setting};

/// Places are counted in thousandths of the screen.
const FULL: f64 = 1000.0;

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
    #[serde(default)]
    small: bool,
    effect: Option<String>,
}

#[derive(Deserialize)]
struct SetSlider {
    what: String,
    percent: f64,
}

#[derive(Deserialize)]
struct SetSystem {
    setting: Setting,
    value: Value,
}

#[derive(Deserialize)]
struct SetMedia {
    action: MediaCommand,
    percent: Option<f64>,
    tab: Option<String>,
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
struct Fill {
    fields: Vec<Field>,
}

#[derive(Deserialize)]
struct Field {
    what: String,
    text: String,
}

#[derive(Deserialize)]
struct MoveApp {
    name: String,
    to: Side,
}

#[derive(Deserialize)]
struct CloseApp {
    name: String,
    which: Option<Which>,
}

#[derive(Deserialize)]
struct OtherScreen {
    to: Option<Side>,
}

#[derive(Deserialize)]
struct Press {
    keys: String,
    effect: String,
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
                    small,
                    effect,
                } = parse(args)?;
                let button = button.unwrap_or(Button::Left);
                let times = times.unwrap_or(1).clamp(1, 3);
                Self::Click {
                    at: place(args)?,
                    what,
                    button,
                    times,
                    small,
                    effect: effect.filter(|effect| !effect.trim().is_empty()),
                }
            }
            "aim" => Self::Aim { at: place(args)? },
            "set_slider" => {
                let SetSlider { what, percent } = parse(args)?;
                Self::SetSlider {
                    at: place(args)?,
                    what,
                    value: percent.clamp(0.0, 100.0) / 100.0,
                }
            }
            "set_system" => {
                let SetSystem { setting, value } = parse(args)?;
                // Sometimes a number comes as one, not as a text.
                let value = value
                    .as_str()
                    .map_or_else(|| value.to_string(), str::to_owned);
                Self::SetSystem {
                    setting,
                    change: Change::read(&value)?,
                }
            }
            "set_media" => {
                let SetMedia {
                    action,
                    percent,
                    tab,
                } = parse(args)?;
                ensure!(
                    action != MediaCommand::Volume || percent.is_some(),
                    "percent eksik"
                );
                Self::SetMedia {
                    command: action,
                    percent: percent.map(|percent| percent.clamp(0.0, 100.0)),
                    tab: tab.filter(|tab| !tab.trim().is_empty()),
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
            "find_on_page" => Self::FindWords {
                words: word(args, "words")?,
            },
            "type_text" => Self::Type {
                text: word(args, "text")?,
                field: None,
            },
            "fill_form" => {
                let Fill { fields } = parse(args)?;
                ensure!(!fields.is_empty(), "hangi alanlar olduğu belli değil");
                let fields = fields.into_iter().map(|it| (it.what, it.text));
                Self::Fill {
                    fields: fields.collect(),
                }
            }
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
            "move_app" => {
                let MoveApp { name, to } = parse(args)?;
                Self::MoveApp { name, to }
            }
            "close_app" => {
                let CloseApp { name, which } = parse(args)?;
                // Less is lost with one window too few.
                let which = which.unwrap_or(Which::Front);
                Self::CloseApp { name, which }
            }
            "other_screen" => {
                let OtherScreen { to } = parse(args)?;
                Self::OtherScreen {
                    to: to.unwrap_or(Side::Other),
                }
            }
            "open_address" => Self::OpenAddress {
                address: word(args, "url")?,
            },
            "show_frame" => read_frame(call)?,
            "sketch" => read_sketch(call)?,
            "wait" => {
                let seconds = args["seconds"].as_f64().unwrap_or(1.0).clamp(0.2, 10.0);
                Self::Wait { seconds }
            }
            "finish" => Self::Finish {
                answer: args["answer"].as_str().unwrap_or_default().to_owned(),
            },
            other => bail!("{other} diye bir araç yok"),
        })
    }
}

pub(super) fn parse<T: DeserializeOwned>(args: &Value) -> Result<T> {
    serde_json::from_value(args.clone()).context("eksik ya da hatalı bilgi")
}

fn word(args: &Value, name: &str) -> Result<String> {
    let text = args[name].as_str();
    Ok(text.with_context(|| format!("{name} eksik"))?.to_owned())
}

pub(super) fn place(args: &Value) -> Result<Point> {
    let At { x, y } = parse(args)?;
    point(x, y)
}

pub(super) fn point(x: f64, y: f64) -> Result<Point> {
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
            small: false,
            effect: None,
        };
        assert_eq!(click, expected);
    }

    #[test]
    fn refuses_places_off_the_screen() {
        assert!(read("click", json!({ "x": 1500, "y": 5, "what": "Ara" })).is_err());
    }

    #[test]
    fn reads_where_a_window_goes() {
        let deed = read("move_app", json!({ "name": "Brave", "to": "left" })).unwrap();
        let (name, to) = ("Brave".into(), Side::Left);
        assert_eq!(deed, Deed::MoveApp { name, to });
        assert!(read("move_app", json!({ "name": "Brave", "to": "yukarı" })).is_err());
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
