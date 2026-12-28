//! Tells questions from orders, and answers from everything else that is said.

use super::matching::{fold, words_of};
use super::talk::is_garbled;

/// Words of requests that want to be told something.
const ASKING: [&str; 18] = [
    "kac", "kacta", "ne", "neler", "nasil", "neden", "niye", "hangi", "hangisi", "kim", "kimin",
    "mi", "mu", "soyle", "oku", "anlat", "acikla", "ozetle",
];
/// These may as well be answered by something that can be seen.
const SHOWING: [&str; 6] = ["goster", "nerede", "nereye", "bak", "kontrol", "hesapla"];

/// "Açar mısın?" is an order, however politely it is put.
const POLITE: [&str; 4] = ["misin", "misiniz", "musun", "musunuz"];
/// But after these it is a question, or something to be told.
const NO_ORDER: [&str; 12] = [
    "soyler", "okur", "anlatir", "aciklar", "ozetler", "cevirir", "bakar", "bilir", "hatirlar",
    "gorur", "var", "hazir",
];

/// Whether there is more to a request than something to do.
pub fn asks_something(request: &str) -> bool {
    has_any(request, &SHOWING) || wants_words(request)
}

/// Whether only words can answer it.
pub fn wants_words(request: &str) -> bool {
    let is_question = request.contains('?') && !is_polite_order(request);
    (is_question || has_any(request, &ASKING)) && !has_any(request, &SHOWING)
}

/// Whether it asks for something to be done: "gönderir misin", "açabilir misin".
/// "Görüyor musun" does not.
fn is_polite_order(request: &str) -> bool {
    let request = fold(request);
    let words = words_of(&request);
    let is_order =
        |verb: &str| verb.ends_with('r') && !verb.ends_with("yor") && !NO_ORDER.contains(&verb);
    let mut pairs = words.windows(2).filter(|pair| POLITE.contains(&pair[1]));
    pairs.next_back().is_some_and(|pair| is_order(pair[0]))
}

/// Whether what the model has said aloud will do for an answer. It often breaks
/// off, and now and then it only says what it is up to.
pub fn is_answer(said: &str) -> bool {
    let is_whole = said.trim_end().ends_with(['.', '!', '?']) && !is_garbled(said);
    let said = fold(said);
    let is_plan = |word: &str| {
        // "Göremiyorum" is an answer, "açıyorum" is not.
        word.ends_with("yorum") && !word.ends_with("miyorum")
            || word.ends_with("acagim")
            || word.ends_with("ecegim")
    };
    is_whole && !words_of(&said).into_iter().any(is_plan)
}

fn has_any(request: &str, wanted: &[&str]) -> bool {
    let request = fold(request);
    words_of(&request).iter().any(|word| wanted.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_questions_from_orders() {
        for request in [
            "En pahalı ürün hangisi?",
            "47 çarpı 6 kaç söyle",
            "ışık açık mı",
            "Bu yazıyı özetler misin?",
            "Sol ekranımda ne var, görüyor musun?",
            "Şarkının adını bilir misin?",
            "Hazır mısın?",
            "Videoyu açar mısın, kaç dakika?",
        ] {
            assert!(wants_words(request) && asks_something(request), "{request}");
        }
        for request in ["ses ayarı nerede, göster", "5 artı 6 hesapla"] {
            assert!(
                !wants_words(request) && asks_something(request),
                "{request}"
            );
        }
        for request in [
            "Siyah kupayı beğen",
            "sesi 30 yap",
            "Bankanın postasını sil",
            "Gözlük olan videoyu açar mısın?",
            "Şu anda bana önerdiği cümleyi gönderir misin?",
            "Sesi biraz kısabilir misiniz?",
            "Beni sesli kanaldan çıkarır mısın?",
        ] {
            assert!(!asks_something(request), "{request}");
        }
    }

    #[test]
    fn knows_an_answer_when_it_is_said() {
        assert!(is_answer("En pahalı ürün 899 TL fiyatıyla Turuncu saat."));
        assert!(is_answer("Mor çizmeyi göremiyorum."));
        for said in [
            "",
            "En pahalı ürün 899",
            "Hesap makinesini açıyorum.",
            "Hemen bakacağım.",
        ] {
            assert!(!is_answer(said), "{said}");
        }
    }
}
