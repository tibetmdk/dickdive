//! Finds the element a person means by its name.

use crate::browser::Element;

/// Lowercases and drops Turkish diacritics, so "GİRİŞ" and "giris" are equal.
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(|letter| match letter {
            'İ' | 'I' | 'ı' => 'i'.to_lowercase(),
            other => other.to_lowercase(),
        })
        .map(|letter| match letter {
            'ş' => 's',
            'ç' => 'c',
            'ğ' => 'g',
            'ü' => 'u',
            'ö' => 'o',
            'â' => 'a',
            'î' => 'i',
            'û' => 'u',
            other => other,
        })
        .collect()
}

pub fn words_of(text: &str) -> Vec<&str> {
    let words = text.split(|letter: char| !letter.is_alphanumeric());
    words.filter(|word| !word.is_empty()).collect()
}

/// Prefers an exact name, then one that starts with the text, then one that
/// contains it. Among equals the shortest name wins.
pub fn find<'a>(elements: &'a [Element], wanted: &str) -> Option<&'a Element> {
    let wanted = fold(wanted.trim());
    elements
        .iter()
        .filter(|element| !element.disabled)
        .filter_map(|element| {
            let name = fold(&element.name);
            let rank = if name == wanted {
                0
            } else if name.starts_with(&wanted) {
                1
            } else if name.contains(&wanted) {
                2
            } else {
                return None;
            };
            Some((rank, name.len(), element))
        })
        .min_by_key(|(rank, length, _)| (*rank, *length))
        .map(|(_, _, element)| element)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::Rect;

    fn button(reference: u64, name: &str) -> Element {
        let rect = Rect {
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0,
        };
        Element {
            reference,
            role: "button".into(),
            name: name.into(),
            rect,
            disabled: false,
            search: false,
            opens: false,
            offscreen: false,
            hidden: false,
        }
    }

    fn found(elements: &[Element], wanted: &str) -> Option<u64> {
        find(elements, wanted).map(|element| element.reference)
    }

    #[test]
    fn folds_turkish_letters() {
        assert_eq!(fold("GİRİŞ IŞIK"), "giris isik");
    }

    #[test]
    fn prefers_the_closest_name() {
        let elements = [
            button(1, "Hemen giriş yap"),
            button(2, "Giriş yap ve devam et"),
            button(3, "Giriş yap"),
        ];
        assert_eq!(found(&elements, "giris yap"), Some(3));
        assert_eq!(found(&elements[..2], "giriş yap"), Some(2));
        assert_eq!(found(&elements[..1], "giriş yap"), Some(1));
        assert_eq!(found(&elements, "çıkış"), None);
    }

    #[test]
    fn skips_disabled_elements() {
        let elements = [Element {
            disabled: true,
            ..button(1, "Kaydet")
        }];
        assert_eq!(found(&elements, "kaydet"), None);
    }
}
