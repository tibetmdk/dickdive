//! Commands simple enough to need no model. Everything else goes to the model.

use super::matching::fold;
use super::phrase::without_full_stop;

#[derive(Debug, PartialEq)]
pub enum Command {
    Click(String),
    Show(String),
    List,
    Approve,
    Decline,
    Stop,
    Quit,
}

/// Reads commands such as "tıkla Giriş yap", "göster Sepet", "listele" and "çık".
pub fn parse(text: &str) -> Option<Command> {
    let text = without_full_stop(text);
    let (verb, target) = text.split_once(' ').unwrap_or((text, ""));
    let target = target.trim().to_owned();
    match (fold(verb).as_str(), target.is_empty()) {
        ("tikla", false) => Some(Command::Click(target)),
        ("goster", false) => Some(Command::Show(target)),
        ("listele", true) => Some(Command::List),
        ("evet" | "onayla" | "olur", true) => Some(Command::Approve),
        ("hayir" | "iptal" | "vazgec", true) => Some(Command::Decline),
        ("dur", true) => Some(Command::Stop),
        ("cik", true) => Some(Command::Quit),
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
        assert_eq!(parse("Evet."), Some(Command::Approve));
    }

    #[test]
    fn rejects_unknown_or_incomplete_commands() {
        assert_eq!(parse("tıkla"), None);
        assert_eq!(parse("hava nasıl"), None);
    }
}
