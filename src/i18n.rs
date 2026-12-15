/// Small, explicit bilingual helper. Keep interface text close to the page
/// that uses it; move to language dictionaries if the translation catalogue
/// becomes large.
pub fn tr(english: bool, zh: &'static str, en: &'static str) -> &'static str {
    if english { en } else { zh }
}
