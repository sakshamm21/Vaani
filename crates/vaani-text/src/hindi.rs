//! Hindi in Latin letters ("Hinglish" spelling), for people who type Hindi that way.
//! Speech models write Hindi in Devanagari; this turns it into the plain spelling people use
//! in chats ("aap kaise ho"), without diacritics. Other text passes through unchanged.

fn consonant(c: char) -> Option<&'static str> {
    Some(match c {
        'क' => "k",
        'ख' => "kh",
        'ग' => "g",
        'घ' => "gh",
        'ङ' => "n",
        'च' => "ch",
        'छ' => "chh",
        'ज' => "j",
        'झ' => "jh",
        'ञ' => "n",
        'ट' => "t",
        'ठ' => "th",
        'ड' => "d",
        'ढ' => "dh",
        'ण' => "n",
        'त' => "t",
        'थ' => "th",
        'द' => "d",
        'ध' => "dh",
        'न' => "n",
        'प' => "p",
        'फ' => "ph",
        'ब' => "b",
        'भ' => "bh",
        'म' => "m",
        'य' => "y",
        'र' => "r",
        'ल' => "l",
        'व' => "v",
        'श' | 'ष' => "sh",
        'स' => "s",
        'ह' => "h",
        // Precomposed nukta letters.
        '\u{958}' => "q",
        '\u{959}' => "kh",
        '\u{95a}' => "g",
        '\u{95b}' => "z",
        '\u{95c}' => "r",
        '\u{95d}' => "rh",
        '\u{95e}' => "f",
        '\u{95f}' => "y",
        _ => return None,
    })
}

/// The spelling of a consonant followed by a nukta (़).
fn with_nukta(c: char) -> Option<&'static str> {
    Some(match c {
        'क' => "q",
        'ख' => "kh",
        'ग' => "g",
        'ज' => "z",
        'ड' => "r",
        'ढ' => "rh",
        'फ' => "f",
        _ => return None,
    })
}

fn vowel(c: char) -> Option<&'static str> {
    Some(match c {
        'अ' => "a",
        'आ' => "aa",
        'इ' => "i",
        'ई' => "ee",
        'उ' => "u",
        'ऊ' => "oo",
        'ऋ' => "ri",
        'ए' => "e",
        'ऐ' => "ai",
        'ओ' => "o",
        'औ' => "au",
        'ऑ' => "o",
        _ => return None,
    })
}

fn matra(c: char) -> Option<&'static str> {
    Some(match c {
        'ा' => "aa",
        'ि' => "i",
        'ी' => "ee",
        'ु' => "u",
        'ू' => "oo",
        'ृ' => "ri",
        'े' => "e",
        'ै' => "ai",
        'ो' => "o",
        'ौ' => "au",
        'ॉ' => "o",
        _ => return None,
    })
}

const VIRAMA: char = '्';
const NUKTA: char = '़';

/// One letter of a word: a consonant (with its vowel sign, if any) or a bare vowel.
#[derive(Debug)]
enum Letter {
    /// Consonant spelling, and its vowel: Some(matra), None for the inherent "a", or
    /// Some("") after a virama.
    C(&'static str, Option<&'static str>),
    V(&'static str),
    /// Anusvara, chandrabindu, visarga or anything else written as is.
    Other(String),
}

fn letters(word: &str) -> Vec<Letter> {
    let mut out = Vec::new();
    let mut chars = word.chars().peekable();
    while let Some(c) = chars.next() {
        if let Some(mut cons) = consonant(c) {
            if chars.peek() == Some(&NUKTA) {
                chars.next();
                cons = with_nukta(c).unwrap_or(cons);
            }
            let v = match chars.peek().copied() {
                Some(VIRAMA) => {
                    chars.next();
                    Some("")
                }
                Some(m) => matra(m).inspect(|_| {
                    chars.next();
                }),
                None => None,
            };
            out.push(Letter::C(cons, v));
        } else if let Some(v) = vowel(c) {
            out.push(Letter::V(v));
        } else {
            let s = match c {
                'ं' | 'ँ' => "n".to_string(),
                'ः' => "h".to_string(),
                '।' | '॥' => ".".to_string(),
                '०'..='९' => char::from(b'0' + (c as u32 - '०' as u32) as u8).to_string(),
                NUKTA | VIRAMA => String::new(),
                c => c.to_string(),
            };
            out.push(Letter::Other(s));
        }
    }
    out
}

/// Everyday words whose chat spelling the letter-by-letter rules can't guess.
fn common(word: &str) -> Option<&'static str> {
    Some(match word {
        "नहीं" | "नही" => "nahi",
        "में" => "mein",
        "मैंने" => "maine",
        "यह" => "yeh",
        "वह" => "woh",
        "ये" => "ye",
        "वो" => "wo",
        "क्यों" => "kyun",
        "क्योंकि" => "kyunki",
        "कुछ" => "kuch",
        "अच्छा" => "accha",
        "अच्छी" => "acchi",
        "अच्छे" => "acche",
        "वाला" => "wala",
        "वाली" => "wali",
        "वाले" => "wale",
        "वहाँ" | "वहां" => "wahan",
        "यहाँ" | "यहां" => "yahan",
        "कहाँ" | "कहां" => "kahan",
        "हाँ" | "हां" => "haan",
        "ठीक" => "theek",
        "बहुत" => "bahut",
        "एक" => "ek",
        "और" => "aur",
        "लेकिन" => "lekin",
        "मतलब" => "matlab",
        "ज़्यादा" | "ज्यादा" => "zyada",
        "थोड़ा" => "thoda",
        "पहले" => "pehle",
        "कहना" => "kehna",
        "रहना" => "rehna",
        "चाहिए" => "chahiye",
        "दिया" => "diya",
        "लिया" => "liya",
        "किया" => "kiya",
        "गया" => "gaya",
        "सब" => "sab",
        _ => return None,
    })
}

/// English words people say inside Hindi sentences, which speech models then write in
/// Devanagari. Spelled letter by letter they come out wrong ("ophis", "miting"). Words that
/// are also Hindi words (सर, लेट, मेल) are left out.
fn english(word: &str) -> Option<&'static str> {
    // Speech models write the nukta letters either way (फ़/फ, ज़/ज).
    let plain: String = word.chars().filter(|c| *c != '\u{93c}').collect();
    let w = plain.replace('\u{95e}', "फ").replace('\u{95b}', "ज");
    Some(match w.as_str() {
        "ऑफिस" | "आफिस" => "office",
        "मीटिंग" => "meeting",
        "प्लीज" => "please",
        "रिपोर्ट" => "report",
        "कॉल" => "call",
        "फोन" => "phone",
        "मैसेज" => "message",
        "टाइम" => "time",
        "सॉरी" | "सारी" => "sorry",
        "थैंक्स" => "thanks",
        "थैंक" => "thank",
        "यू" => "you",
        "ओके" | "ओक" => "okay",
        "डन" => "done",
        "प्रॉब्लम" | "प्रोब्लम" => "problem",
        "एक्चुअली" => "actually",
        "बेसिकली" => "basically",
        "टीम" => "team",
        "प्रोजेक्ट" => "project",
        "डेडलाइन" => "deadline",
        "ईमेल" => "email",
        "सेंड" => "send",
        "चेक" => "check",
        "अपडेट" => "update",
        "वर्क" => "work",
        "लैपटॉप" => "laptop",
        "मोबाइल" => "mobile",
        "नंबर" => "number",
        "कंप्यूटर" => "computer",
        "इंटरनेट" => "internet",
        "वीडियो" => "video",
        "ऑनलाइन" => "online",
        "क्लाइंट" => "client",
        "बॉस" => "boss",
        "मैडम" => "madam",
        "हेलो" | "हैलो" => "hello",
        "बाय" => "bye",
        "मॉर्निंग" => "morning",
        "नाइट" => "night",
        "वीकेंड" => "weekend",
        "प्लान" => "plan",
        "ऑर्डर" => "order",
        "पेमेंट" => "payment",
        "लिंक" => "link",
        "ऐप" => "app",
        "फाइल" => "file",
        "कोड" => "code",
        "बग" => "bug",
        "फिक्स" => "fix",
        "टेस्ट" => "test",
        "रेडी" => "ready",
        "स्टार्ट" => "start",
        "लंच" => "lunch",
        "डिनर" => "dinner",
        "कॉफी" => "coffee",
        "सिस्टम" => "system",
        "डेटा" | "डाटा" => "data",
        "शेयर" => "share",
        "ग्रुप" => "group",
        "चैट" => "chat",
        "स्क्रीन" => "screen",
        "सेटिंग" => "setting",
        "सेटिंग्स" => "settings",
        "कॉलेज" => "college",
        "क्लास" => "class",
        "एग्जाम" => "exam",
        "बिजी" => "busy",
        "फ्री" => "free",
        "सीरियसली" => "seriously",
        "ऑलरेडी" => "already",
        "एक्सप्लेन" => "explain",
        "डिस्कस" => "discuss",
        "कन्फर्म" => "confirm",
        "मैनेज" => "manage",
        _ => return None,
    })
}

fn romanize_word(word: &str) -> String {
    if let Some(w) = common(word).or_else(|| english(word)) {
        return w.to_string();
    }
    let ls = letters(word);
    // Which letters end up with a vowel sound. Hindi drops the inherent "a" at the end of a
    // word ("kaam", not "kaama") and between a vowel and a consonant that has its own vowel
    // ("samajhna"). Deciding right to left lets each drop see the ones after it.
    let mut voiced: Vec<bool> = ls
        .iter()
        .map(|l| {
            matches!(l, Letter::V(_) | Letter::C(_, None))
                || matches!(l, Letter::C(_, Some(v)) if !v.is_empty())
        })
        .collect();
    let sounds = |l: &Letter| matches!(l, Letter::C(..) | Letter::V(_));
    let last = ls.iter().rposition(sounds);
    let mut drop = vec![false; ls.len()];
    for i in (0..ls.len()).rev() {
        if !matches!(ls[i], Letter::C(_, None)) {
            continue;
        }
        let at_end = Some(i) == last && i > 0;
        let between = i > 0
            && voiced[i - 1]
            && matches!(ls.get(i + 1), Some(Letter::C(..)))
            && voiced.get(i + 1) == Some(&true);
        if at_end || between {
            drop[i] = true;
            voiced[i] = false;
        }
    }
    let mut out = String::new();
    for (i, l) in ls.iter().enumerate() {
        match l {
            Letter::V(v) => out.push_str(v),
            Letter::Other(s) => out.push_str(s),
            Letter::C(c, Some(v)) => {
                out.push_str(c);
                // Long vowels at the end of a word are written short: "mera", "kya",
                // "bhi", "nahi", "paani".
                out.push_str(match *v {
                    "aa" if Some(i) == last => "a",
                    "ee" if Some(i) == last => "i",
                    v => v,
                });
            }
            Letter::C(c, None) => {
                out.push_str(c);
                if !drop[i] {
                    out.push('a');
                }
            }
        }
    }
    out
}

/// Whether `text` contains Devanagari.
pub fn has_devanagari(text: &str) -> bool {
    text.chars().any(|c| ('\u{900}'..='\u{97f}').contains(&c))
}

/// Write Devanagari words in Latin letters; everything else is kept.
pub fn romanize(text: &str) -> String {
    if !has_devanagari(text) {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut word = String::new();
    for c in text.chars() {
        if ('\u{900}'..='\u{97f}').contains(&c) {
            word.push(c);
        } else {
            if !word.is_empty() {
                out.push_str(&romanize_word(&word));
                word.clear();
            }
            out.push(c);
        }
    }
    if !word.is_empty() {
        out.push_str(&romanize_word(&word));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_words() {
        for (hi, en) in [
            ("आप कैसे हो", "aap kaise ho"),
            ("मैं ठीक हूँ", "main theek hoon"),
            ("काम", "kaam"),
            ("नमस्ते", "namaste"),
            ("समझना", "samajhna"),
            ("क्या", "kya"),
            ("ज़रूर", "zaroor"),
            ("घर", "ghar"),
            ("मेरा नाम राम है।", "mera naam raam hai."),
            ("कल 5 बजे meeting है", "kal 5 baje meeting hai"),
            ("मैं भी नहीं जानता", "main bhi nahi jaanta"),
            ("यह बहुत अच्छा है", "yeh bahut accha hai"),
            ("पानी", "paani"),
            ("क्यों नहीं", "kyun nahi"),
            ("मुझे कुछ चाहिए", "mujhe kuch chahiye"),
            ("कल ऑफिस में मीटिंग है", "kal office mein meeting hai"),
            ("प्लीज़ मुझे कॉल करना", "please mujhe call karna"),
        ] {
            assert_eq!(romanize(hi), en, "{hi}");
        }
    }

    #[test]
    fn other_text_untouched() {
        assert_eq!(romanize("Hello, world!"), "Hello, world!");
        assert!(!has_devanagari("abc"));
    }
}
