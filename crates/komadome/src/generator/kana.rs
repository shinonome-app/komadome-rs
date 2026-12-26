//! Kana processing utilities for Japanese text sorting
//!
//! Ported from Ruby komadome/app/lib/kana.rb

/// Roman letter to kana mapping
pub const ROMA2KANA: &[(&str, Option<&str>)] = &[
    ("a", Some("あ")),
    ("i", Some("い")),
    ("u", Some("う")),
    ("e", Some("え")),
    ("o", Some("お")),
    ("ka", Some("か")),
    ("ki", Some("き")),
    ("ku", Some("く")),
    ("ke", Some("け")),
    ("ko", Some("こ")),
    ("sa", Some("さ")),
    ("si", Some("し")),
    ("su", Some("す")),
    ("se", Some("せ")),
    ("so", Some("そ")),
    ("ta", Some("た")),
    ("ti", Some("ち")),
    ("tu", Some("つ")),
    ("te", Some("て")),
    ("to", Some("と")),
    ("na", Some("な")),
    ("ni", Some("に")),
    ("nu", Some("ぬ")),
    ("ne", Some("ね")),
    ("no", Some("の")),
    ("ha", Some("は")),
    ("hi", Some("ひ")),
    ("hu", Some("ふ")),
    ("he", Some("へ")),
    ("ho", Some("ほ")),
    ("ma", Some("ま")),
    ("mi", Some("み")),
    ("mu", Some("む")),
    ("me", Some("め")),
    ("mo", Some("も")),
    ("ya", Some("や")),
    ("yu", Some("ゆ")),
    ("yo", Some("よ")),
    ("ra", Some("ら")),
    ("ri", Some("り")),
    ("ru", Some("る")),
    ("re", Some("れ")),
    ("ro", Some("ろ")),
    ("wa", Some("わ")),
    ("wo", Some("を")),
    ("nn", Some("ん")),
    ("zz", None), // その他
];

/// The first characters of a reading (sortkey) that belong to the page of a kana, as the
/// published site decides it (`getKanaQuery` of the old system): the voiced, the half-voiced
/// and the katakana forms go with the plain hiragana ("ぱんとまいむ" and "ハ…" are on the page of
/// は). A reading that starts with none of them is on the page of the others ("zz").
pub const KANA_VARIANTS: &[(&str, &str)] = &[
    ("あ", "あア"),
    ("い", "いイ"),
    ("う", "うウヴ"),
    ("え", "えエ"),
    ("お", "おオ"),
    ("か", "かがカガ"),
    ("き", "きぎキギ"),
    ("く", "くぐクグ"),
    ("け", "けげケゲ"),
    ("こ", "こごコゴ"),
    ("さ", "さざサザ"),
    ("し", "しじシジ"),
    ("す", "すずスズ"),
    ("せ", "せぜセゼ"),
    ("そ", "そぞソゾ"),
    ("た", "ただタダ"),
    ("ち", "ちぢチヂ"),
    ("つ", "つづツヅ"),
    ("て", "てでテデ"),
    ("と", "とどトド"),
    ("な", "なナ"),
    ("に", "にニ"),
    ("ぬ", "ぬヌ"),
    ("ね", "ねネ"),
    ("の", "のノ"),
    ("は", "はばぱハバパ"),
    ("ひ", "ひびぴヒビピ"),
    ("ふ", "ふぶぷフブプ"),
    ("へ", "へべぺヘベペ"),
    ("ほ", "ほぼぽホボポ"),
    ("ま", "まマ"),
    ("み", "みミ"),
    ("む", "むム"),
    ("め", "めメ"),
    ("も", "もモ"),
    ("や", "やヤ"),
    ("ゆ", "ゆユ"),
    ("よ", "よヨ"),
    ("ら", "らラ"),
    ("り", "りリ"),
    ("る", "るル"),
    ("れ", "れレ"),
    ("ろ", "ろロ"),
    ("わ", "わワ"),
    ("を", "をヲ"),
    ("ん", "んン"),
];

/// Opening quotation marks at the start of a reading. The published site skips them:
/// "「うえにすにしす」かいせつ" is on the page of う.
pub const LEADING_QUOTES: &str = "“「『";

/// The regular expression (PostgreSQL) of the readings that start with a kana of any page.
/// A reading that does not match is on the page of the others ("zz"). The ranges are those
/// of the old system; they take in the voiced forms, and also small kana such as "っ",
/// which are on no page there either.
pub const ANY_KANA_PATTERN: &str =
    "^[“「『]*[あいうえおか-もやゆよら-ろわをんアイウエオカ-モヤユヨラ-ロワヲンヴ]";

/// The regular expression (PostgreSQL) of the readings on the page of `kana` (a plain
/// hiragana, as in `ROMA2KANA`). `None` for a character that has no page.
pub fn sortkey_pattern(kana: &str) -> Option<String> {
    KANA_VARIANTS
        .iter()
        .find(|(k, _)| *k == kana)
        .map(|(_, variants)| format!("^[{LEADING_QUOTES}]*[{variants}]"))
}

/// The kana whose page a reading is on, by the same rule as `sortkey_pattern`. `None` when
/// it is on the page of the others.
pub fn kana_of_sortkey(sortkey: &str) -> Option<&'static str> {
    let first = sortkey.chars().find(|c| !LEADING_QUOTES.contains(*c))?;
    KANA_VARIANTS
        .iter()
        .find(|(_, variants)| variants.contains(first))
        .map(|(kana, _)| *kana)
}

/// Characters in each kana column
pub const COLUMN_CHARS: &[(&str, &str)] = &[
    ("a", "あいうえお"),
    ("ka", "かきくけこ"),
    ("sa", "さしすせそ"),
    ("ta", "たちつてと"),
    ("na", "なにぬねの"),
    ("ha", "はひふへほ"),
    ("ma", "まみむめも"),
    ("ya", "やゆよ"),
    ("ra", "らりるれろ"),
    ("wa", "わをん"),
    ("zz", ""), // その他
];

/// All kana symbols in order
pub const SYMBOLS: &[&str] = &[
    "a", "i", "u", "e", "o", "ka", "ki", "ku", "ke", "ko", "sa", "si", "su", "se", "so", "ta",
    "ti", "tu", "te", "to", "na", "ni", "nu", "ne", "no", "ha", "hi", "hu", "he", "ho", "ma", "mi",
    "mu", "me", "mo", "ya", "yu", "yo", "ra", "ri", "ru", "re", "ro", "wa", "wo", "nn", "zz",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kana {
    pub symbol: String,
    pub index: usize,
}

impl Kana {
    /// Create a Kana from a symbol string
    pub fn from_symbol(symbol: &str) -> Option<Self> {
        SYMBOLS.iter().position(|&s| s == symbol).map(|index| Self {
            symbol: symbol.to_string(),
            index,
        })
    }

    /// The kana page of a reading (sortkey), by the rule of the published site
    /// (`kana_of_sortkey`): "ぱ…", "ハ…" and "「は…" are all は. Anything else is "zz".
    pub fn from_kana(sortkey: &str) -> Self {
        let symbol = kana_of_sortkey(sortkey)
            .and_then(|kana| ROMA2KANA.iter().find(|(_, k)| *k == Some(kana)))
            .map_or("zz", |(symbol, _)| *symbol);
        Self::from_symbol(symbol).expect("ROMA2KANA and SYMBOLS list the same symbols")
    }

    /// Get the display kana character for this symbol
    pub fn display_char(&self) -> Option<&'static str> {
        ROMA2KANA
            .iter()
            .find(|(s, _)| *s == self.symbol)
            .and_then(|(_, k)| *k)
    }

    /// Get column symbol and index within that column for this kana
    /// Equivalent to Ruby's Kana#to_symbol_and_index
    /// Returns (column_symbol, index_within_column)
    pub fn to_symbol_and_index(&self) -> (&'static str, usize) {
        let kana_char = self.display_char().unwrap_or("");
        if kana_char.is_empty() {
            return ("zz", 0);
        }
        for (col_symbol, chars) in COLUMN_CHARS {
            if let Some(idx) = chars.find(kana_char) {
                // find returns byte offset; convert to char index
                let char_idx = chars[..idx].chars().count();
                return (col_symbol, char_idx);
            }
        }
        ("zz", 0)
    }
}

/// Representative display character for a kana column (あ, か, ..., 他).
///
/// Single source of truth for the column labels used by the 作家リスト
/// footer navigation and consolidated pages.
pub fn column_display(column: &str) -> &'static str {
    match column {
        "a" => "あ",
        "ka" => "か",
        "sa" => "さ",
        "ta" => "た",
        "na" => "な",
        "ha" => "は",
        "ma" => "ま",
        "ya" => "や",
        "ra" => "ら",
        "wa" => "わ",
        _ => "他",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reading_is_on_the_page_of_its_plain_hiragana() {
        // (reading, page): the rule of getKanaQuery of the old system
        for (sortkey, kana) in [
            ("はなし", Some("は")),
            ("ぱんとまいむ", Some("は")),
            ("ぶるーへろん", Some("ふ")),
            ("メーテーのあさ", Some("め")),
            ("アツシヤアけのほうかい", Some("あ")),
            ("ヴエニス", Some("う")),
            ("「うえにすにしす」かいせつ", Some("う")),
            ("『“ちやありい", Some("ち")),
            ("っ", None),
            ("ゐ", None),
            ("ABC", None),
            ("「", None),
            ("", None),
        ] {
            assert_eq!(kana_of_sortkey(sortkey), kana, "{sortkey}");
        }
        assert_eq!(Kana::from_kana("ぱんとまいむ").symbol, "ha");
        assert_eq!(Kana::from_kana("ABC").symbol, "zz");
    }

    #[test]
    fn the_pattern_of_a_page_is_that_of_the_old_system() {
        assert_eq!(sortkey_pattern("は").unwrap(), "^[“「『]*[はばぱハバパ]");
        assert_eq!(sortkey_pattern("う").unwrap(), "^[“「『]*[うウヴ]");
        assert_eq!(sortkey_pattern("他"), None);
        // every kana with a page has a pattern
        for (symbol, kana) in ROMA2KANA {
            if let Some(kana) = kana {
                assert!(sortkey_pattern(kana).is_some(), "{symbol}");
            }
        }
    }

    #[test]
    fn test_from_symbol() {
        let kana = Kana::from_symbol("ka").unwrap();
        assert_eq!(kana.symbol, "ka");
        assert_eq!(kana.display_char(), Some("か"));
    }
}
