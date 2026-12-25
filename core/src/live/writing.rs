//! Reads what it takes to write something: a click into the field, the text, and
//! maybe Enter.

use anyhow::Result;
use serde::Deserialize;

use super::deed::{Button, Deed};
use super::reading::{parse, place};
use super::wire::Call;

#[derive(Deserialize)]
struct Writing {
    what: Option<String>,
    #[serde(default)]
    replace: bool,
    enter: Option<String>,
}

/// The model sometimes answers whether to press Enter instead of what it does.
fn means_no(effect: &str) -> bool {
    let effect = effect.trim().to_lowercase();
    ["", "false", "no", "none", "null", "yok", "hayır"].contains(&effect.as_str())
}

impl Deed {
    /// What a call comes down to, one after the other. Writing into a field
    /// begins with a click on it and may end with Enter.
    pub fn read_all(call: &Call) -> Result<Vec<Self>> {
        let mut deed = Self::read(call)?;
        let Self::Type { field, .. } = &mut deed else {
            return Ok(vec![deed]);
        };
        let Writing {
            what,
            replace,
            enter,
        } = parse(&call.args)?;
        let press = |keys: &[&str], effect: String| Self::Press {
            keys: keys.iter().map(|key| (*key).to_owned()).collect(),
            effect,
        };
        let mut deeds = Vec::new();
        if let Ok(at) = place(&call.args) {
            let what = what.unwrap_or_else(|| "yazı alanı".to_owned());
            *field = Some(what.clone());
            deeds.push(Self::Click {
                at,
                what,
                button: Button::Left,
                times: 1,
                small: false,
                effect: None,
            });
        }
        if replace {
            deeds.push(press(&["ctrl", "a"], "alandakini seçer".to_owned()));
        }
        deeds.push(deed);
        let enter = enter.filter(|effect| !means_no(effect));
        deeds.extend(enter.map(|effect| press(&["enter"], effect)));
        Ok(deeds)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    #[test]
    fn writing_into_a_field_is_done_in_order() {
        let call = |args: Value| Call {
            id: String::new(),
            name: "type_text".to_owned(),
            args,
        };
        for enter in ["", "false", "Hayır"] {
            let only = call(json!({ "text": "selam", "enter": enter }));
            assert_eq!(Deed::read_all(&only).unwrap().len(), 1);
        }
        let all = json!({ "text": "lamba", "x": 500, "y": 250, "what": "Ara", "replace": true, "enter": "arar" });
        let deeds = Deed::read_all(&call(all)).unwrap();
        assert!(matches!(&deeds[0], Deed::Click { what, .. } if what == "Ara"));
        assert!(matches!(&deeds[1], Deed::Press { keys, .. } if keys == &["ctrl", "a"]));
        assert!(
            matches!(&deeds[2], Deed::Type { text, field: Some(field) } if text == "lamba" && field == "Ara")
        );
        assert!(matches!(&deeds[3], Deed::Press { effect, .. } if effect == "arar"));
        assert_eq!(deeds.len(), 4);
    }
}
