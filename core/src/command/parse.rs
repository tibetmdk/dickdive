//! Commands simple enough to need no model. Everything else goes to the model.

use super::matching::fold;
use super::phrase::{Phrase, without_full_stop};

#[derive(Debug, PartialEq)]
pub enum Command {
    Click(String),
    Show(String),
    List,
    Approve,
    Decline,
    /// The last thing done was not what was meant.
    Wrong,
    Stop,
    Quit,
}

/// Reads commands such as "tıkla Giriş yap", "göster Sepet", "listele" and "çık".
pub fn parse(text: &str) -> Option<Command> {
    alone(&Phrase::new(text).words().join(" ")).or_else(|| with_target(without_full_stop(text)))
}

fn alone(words: &str) -> Option<Command> {
    Some(match words {
        "listele" => Command::List,
        "evet" | "onayla" | "olur" | "tamam" | "tamam yap" | "evet yap" => Command::Approve,
        "hayir" | "iptal" | "vazgec" | "yapma" | "hayir yapma" => Command::Decline,
        "yanlis" | "yanlis yaptin" | "oyle degil" | "hayir yanlis" => Command::Wrong,
        "dur" => Command::Stop,
        "cik" => Command::Quit,
        _ => return None,
    })
}

fn with_target(text: &str) -> Option<Command> {
    let (verb, target) = text.split_once(' ')?;
    let target = target.trim().to_owned();
    match fold(verb).as_str() {
        "tikla" => Some(Command::Click(target)),
        "goster" => Some(Command::Show(target)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_commands_with_or_without_turkish_letters() {
        assert_eq!(
            parse("Tıkla Giriş yap"),
            Some(Command::Click("Giriş yap".into()))
        );
        assert_eq!(parse("goster Sepet"), Some(Command::Show("Sepet".into())));
        assert_eq!(parse(" listele "), Some(Command::List));
        assert_eq!(parse("Çık"), Some(Command::Quit));
        assert_eq!(parse("Evet, lütfen."), Some(Command::Approve));
    }

    #[test]
    fn rejects_unknown_or_incomplete_commands() {
        assert_eq!(parse("tıkla"), None);
        assert_eq!(parse("hava nasıl"), None);
    }
}
