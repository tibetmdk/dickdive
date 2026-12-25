//! Keys whose effect takes a moment to show.

use crate::live::Deed;

/// They make something load or go away.
const LOADING: [&str; 10] = [
    "enter",
    "return",
    "f5",
    "ctrl+r",
    "alt+left",
    "alt+right",
    "ctrl+w",
    "ctrl+t",
    "ctrl+shift+t",
    "alt+f4",
];

/// The keys that a deed presses, when it is some of those.
pub fn loading_keys(deed: &Deed) -> Option<String> {
    let Deed::Press { keys, .. } = deed else {
        return None;
    };
    let keys = keys.join("+");
    LOADING.contains(&keys.as_str()).then_some(keys)
}
