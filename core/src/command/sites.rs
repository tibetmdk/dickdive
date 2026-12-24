//! Sites people open and search by name.

pub const YOUTUBE: &str = "YouTube";

pub struct Site {
    /// Ways to say it, folded.
    names: &'static [&'static str],
    pub title: &'static str,
    pub address: &'static str,
    /// Where a search leads, up to the words searched for.
    pub search: Option<&'static str>,
}

const fn site(
    names: &'static [&'static str],
    title: &'static str,
    address: &'static str,
    search: Option<&'static str>,
) -> Site {
    Site {
        names,
        title,
        address,
        search,
    }
}

const SITES: [Site; 20] = [
    site(
        &["youtube", "yutub"],
        YOUTUBE,
        "https://www.youtube.com/",
        Some("https://www.youtube.com/results?search_query="),
    ),
    site(
        &["google", "gugil"],
        "Google",
        "https://www.google.com/",
        Some("https://www.google.com/search?q="),
    ),
    site(
        &["vikipedi", "wikipedia", "vikipedia"],
        "Vikipedi",
        "https://tr.wikipedia.org/",
        Some("https://tr.wikipedia.org/w/index.php?search="),
    ),
    site(
        &["github"],
        "GitHub",
        "https://github.com/",
        Some("https://github.com/search?q="),
    ),
    site(
        &["gmail", "g mail"],
        "Gmail",
        "https://mail.google.com/",
        None,
    ),
    site(
        &["google haritalar", "haritalar", "google maps"],
        "Google Haritalar",
        "https://www.google.com/maps",
        Some("https://www.google.com/maps/search/"),
    ),
    site(
        &["google ceviri", "ceviri"],
        "Google Çeviri",
        "https://translate.google.com/",
        None,
    ),
    site(
        &["whatsapp", "vatsap"],
        "WhatsApp",
        "https://web.whatsapp.com/",
        None,
    ),
    site(
        &["instagram"],
        "Instagram",
        "https://www.instagram.com/",
        None,
    ),
    site(&["twitter", "x"], "X", "https://x.com/", None),
    site(
        &["reddit"],
        "Reddit",
        "https://www.reddit.com/",
        Some("https://www.reddit.com/search/?q="),
    ),
    site(&["twitch"], "Twitch", "https://www.twitch.tv/", None),
    site(&["netflix"], "Netflix", "https://www.netflix.com/", None),
    site(&["spotify"], "Spotify", "https://open.spotify.com/", None),
    site(
        &["chatgpt", "chat gpt"],
        "ChatGPT",
        "https://chatgpt.com/",
        None,
    ),
    site(
        &["trendyol"],
        "Trendyol",
        "https://www.trendyol.com/",
        Some("https://www.trendyol.com/sr?q="),
    ),
    site(
        &["hepsiburada"],
        "Hepsiburada",
        "https://www.hepsiburada.com/",
        Some("https://www.hepsiburada.com/ara?q="),
    ),
    site(
        &["amazon"],
        "Amazon",
        "https://www.amazon.com.tr/",
        Some("https://www.amazon.com.tr/s?k="),
    ),
    site(
        &["eksi sozluk", "eksi"],
        "Ekşi Sözlük",
        "https://eksisozluk.com/",
        None,
    ),
    site(&["linkedin"], "LinkedIn", "https://www.linkedin.com/", None),
];

/// Endings of "YouTube'u aç" and of "YouTube'a git".
pub const TOWARDS: [&str; 14] = [
    "", "i", "u", "yi", "yu", "e", "a", "ye", "ya", "si", "su", "ni", "nu", "ne",
];
/// Endings of "YouTube'dan çal".
pub const FROM: [&str; 4] = ["dan", "den", "tan", "ten"];
/// Endings of "YouTube'da ara".
pub const INSIDE: [&str; 6] = ["da", "de", "ta", "te", "nda", "nde"];

/// Splits a folded text into the site it starts with and what comes after. The
/// site's name has to carry one of the endings.
pub fn leading_site<'a>(text: &'a str, endings: &[&str]) -> Option<(&'static Site, &'a str)> {
    let candidates = SITES
        .iter()
        .flat_map(|site| site.names.iter().map(move |name| (site, *name)));
    candidates
        .filter_map(|(site, name)| {
            let rest = text.strip_prefix(name)?;
            let (ending, rest) = rest.split_once(' ').unwrap_or((rest, ""));
            let ending = ending.trim_start_matches('\'');
            endings
                .contains(&ending)
                .then_some((name.len(), site, rest.trim()))
        })
        // "google haritalar" over "google".
        .max_by_key(|(length, ..)| *length)
        .map(|(_, site, rest)| (site, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_sites_by_name_and_ending() {
        let (site, rest) = leading_site("youtube'da lofi ara", &INSIDE).unwrap();
        assert_eq!((site.title, rest), ("YouTube", "lofi ara"));
        let (site, rest) = leading_site("google haritalari ac", &["i"]).unwrap();
        assert_eq!((site.title, rest), ("Google Haritalar", "ac"));
        assert!(leading_site("youtuber ac", &TOWARDS).is_none());
        assert!(leading_site("xbox ac", &TOWARDS).is_none());
    }
}
