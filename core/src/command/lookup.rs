//! Recognises requests to search a site or to play something.

use serde_json::json;

use super::phrase::Phrase;
use super::reflex::Reflex;
use super::sites::{FROM, INSIDE, Site, TOWARDS, YOUTUBE, leading_site};

const PLAY: [&str; 6] = ["cal", "ac", "oynat", "baslat", "dinlet", "izlet"];
const SEARCH: [&str; 3] = ["ara", "arat", "aratir"];

/// Ways to ask for the first result, after a search.
const FIRST: [&str; 5] = [
    "ilkini",
    "ilk videoyu",
    "ilk sarkiyi",
    "ilk sonucu",
    "birincisini",
];

/// What one wants to do with the words looked for.
#[derive(PartialEq)]
enum Wish {
    Search,
    Play,
}

pub fn recognise(phrase: &Phrase) -> Option<Reflex> {
    let words = phrase.words();
    let (site, start, end, wish) = on_a_site(&words).or_else(|| just_play(&words))?;
    let wanted = phrase.as_written(start..end);
    if wanted.is_empty() {
        return None;
    }
    let address = format!("{}{}", site.search?, encode(&wanted));
    let open = ("tabs.open", json!({ "url": &address }));
    match wish {
        Wish::Search => Some(Reflex::new([open], format!("{}: “{wanted}”", site.title))),
        Wish::Play if site.title == YOUTUBE => {
            let play = ("media.playFirst", json!({ "results": address }));
            Some(Reflex::new([open, play], format!("Çalıyor: “{wanted}”")))
        }
        Wish::Play => None,
    }
}

/// "YouTube'da lofi ara", "YouTube'dan lofi çal", "YouTube'u aç, lofi ara, ilk
/// videoyu başlat". Returns the site and where the words looked for are.
fn on_a_site(words: &[&str]) -> Option<(&'static Site, usize, usize, Wish)> {
    let text = words.join(" ");
    let after = |rest: &str| words.len() - rest.split(' ').count();
    let (site, start) = match leading_site(&text, &TOWARDS) {
        Some((site, rest)) => (site, after(rest.strip_prefix("ac ")?)),
        None => {
            let (site, rest) = leading_site(&text, &[&INSIDE[..], &FROM[..]].concat())?;
            (site, after(rest))
        }
    };

    if let Some(search) = words
        .iter()
        .skip(start)
        .position(|word| SEARCH.contains(word))
    {
        let end = start + search;
        let rest = words[end + 1..].join(" ");
        let plays_first = FIRST.iter().any(|first| {
            rest.strip_prefix(first)
                .is_some_and(|verb| PLAY.contains(&verb.trim()))
        });
        return match rest.is_empty() {
            true => Some((site, start, end, Wish::Search)),
            false => plays_first.then_some((site, start, end, Wish::Play)),
        };
    }
    let end = words.len().checked_sub(1).filter(|end| *end > start)?;
    PLAY.contains(&words[end])
        .then_some((site, start, end, Wish::Play))
}

/// "Barış Manço çal"
fn just_play(words: &[&str]) -> Option<(&'static Site, usize, usize, Wish)> {
    let (last, before) = words.split_last()?;
    let (site, _) = leading_site("youtube", &TOWARDS)?;
    (*last == "cal" && !before.is_empty()).then_some((site, 0, before.len(), Wish::Play))
}

/// Percent-encodes everything but letters and digits.
fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(request: &str) -> Option<String> {
        recognise(&Phrase::new(request)).map(|reflex| reflex.done)
    }

    #[test]
    fn searches_a_site() {
        assert_eq!(
            answer("YouTube'da Barış Manço ara").unwrap(),
            "YouTube: “Barış Manço”"
        );
        assert_eq!(
            answer("Google'da hava durumu ara.").unwrap(),
            "Google: “hava durumu”"
        );
    }

    #[test]
    fn plays_the_first_result() {
        for request in [
            "youtube'u aç, lofi ara, ilk videoyu başlat",
            "YouTube'da lofi ara ve ilkini aç",
            "youtube'dan lofi çal",
            "youtube'da lofi aç",
            "bana lofi çal",
        ] {
            assert_eq!(answer(request).unwrap(), "Çalıyor: “lofi”", "{request}");
        }
    }

    #[test]
    fn leaves_everything_else_to_the_model() {
        for request in [
            "youtube'da lofi ara, ikincisini aç",
            "youtube'da ne izlesem",
            "youtube'u aç",
            "vikipedi'de istanbul maddesini aç",
            "istanbul'da hava nasıl",
            "çal",
        ] {
            assert_eq!(answer(request), None, "{request}");
        }
    }

    #[test]
    fn encodes_every_letter() {
        assert_eq!(encode("Barış a&b"), "Bar%C4%B1%C5%9F%20a%26b");
    }
}
