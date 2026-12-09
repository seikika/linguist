//! Popular languages, from upstream's `popular.yml`.

use crate::{DetectedLanguage, definitions};
use std::sync::LazyLock;

const POPULAR_DATA: &str = include_str!("../definitions/popular.yml");

/// Names listed in `popular.yml`, in file order.
static POPULAR: LazyLock<Vec<String>> = LazyLock::new(|| {
    serde_yaml_ng::from_str(POPULAR_DATA)
        .expect("Failed to parse definitions/popular.yml - this is a bug in the vendored data")
});

/// Returns `true` if `language_name` is one of upstream linguist's popular languages.
///
/// GitHub lists popular languages first in its language pickers; the list is maintained by
/// GitHub staff in upstream's `popular.yml`. The name must match a language name exactly
/// (as in [`DetectedLanguage::name`]). Popularity has no effect on detection.
///
/// # Examples
///
/// ```
/// use linguist::is_popular;
///
/// assert!(is_popular("Rust"));
/// assert!(!is_popular("COBOL"));
/// ```
pub fn is_popular(language_name: &str) -> bool {
    POPULAR.iter().any(|name| name == language_name)
}

/// Returns the popular languages in upstream's order: sorted by name, ignoring case
/// (`Language.popular` in upstream linguist).
///
/// # Examples
///
/// ```
/// use linguist::popular_languages;
///
/// let names: Vec<&str> = popular_languages().iter().map(|lang| lang.name).collect();
/// assert_eq!(names[..3], ["C", "C#", "C++"]);
/// assert!(names.contains(&"TypeScript"));
/// ```
pub fn popular_languages() -> Vec<DetectedLanguage> {
    let mut languages: Vec<DetectedLanguage> = POPULAR
        .iter()
        .filter_map(|name| {
            definitions::LANGUAGES
                .get_key_value(name)
                .map(|(name, definition)| DetectedLanguage {
                    name: name.as_str(),
                    definition,
                })
        })
        .collect();
    languages.sort_by_key(|lang| lang.name.to_lowercase());
    languages
}
