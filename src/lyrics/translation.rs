use crate::lyrics::multilingual::{LyricsLanguageDetector, TeluguTransliterator};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranslatedLine {
    pub original: String,
    pub romanized: Option<String>,
    pub translation: Option<String>,
}

pub fn offline_romanize_line(text: &str) -> Option<String> {
    if LyricsLanguageDetector::contains_telugu_script(text) {
        let latin = TeluguTransliterator::transliterate_to_latin(text);
        if !latin.is_empty() {
            return Some(latin);
        }
    }
    None
}

pub trait TranslationProvider: Send + Sync {
    fn provider_name(&self) -> &str;
    fn is_configured(&self) -> bool;
}

pub struct NoOpTranslationProvider;

impl TranslationProvider for NoOpTranslationProvider {
    fn provider_name(&self) -> &str {
        "Offline Transliteration Only"
    }

    fn is_configured(&self) -> bool {
        false
    }
}
