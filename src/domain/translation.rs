use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Valid ISO 639-1 language codes
pub const VALID_LOCALES: &[&str] = &[
    "aa", "ab", "ae", "af", "ak", "am", "an", "ar", "as", "av", "ay", "az",
    "ba", "be", "bg", "bh", "bi", "bm", "bn", "bo", "br", "bs",
    "ca", "ce", "ch", "co", "cr", "cs", "cu", "cv", "cy",
    "da", "de", "dv", "dz",
    "ee", "el", "en", "eo", "es", "et", "eu",
    "fa", "ff", "fi", "fj", "fo", "fr", "fy",
    "ga", "gd", "gl", "gn", "gu", "gv",
    "ha", "he", "hi", "ho", "hr", "ht", "hu", "hy", "hz",
    "ia", "id", "ie", "ig", "ii", "ik", "io", "is", "it", "iu",
    "ja", "jv",
    "ka", "kg", "ki", "kj", "kk", "kl", "km", "kn", "ko", "kr", "ks", "ku", "kv", "kw", "ky",
    "la", "lb", "lg", "li", "ln", "lo", "lt", "lu", "lv",
    "mg", "mh", "mi", "mk", "ml", "mn", "mr", "ms", "mt", "my",
    "na", "nb", "nd", "ne", "ng", "nl", "nn", "no", "nr", "nv", "ny",
    "oc", "oj", "om", "or", "os",
    "pa", "pi", "pl", "ps", "pt",
    "qu",
    "rm", "rn", "ro", "ru", "rw",
    "sa", "sc", "sd", "se", "sg", "si", "sk", "sl", "sm", "sn", "so", "sq", "sr", "ss", "st", "su", "sv", "sw",
    "ta", "te", "tg", "th", "ti", "tk", "tl", "tn", "to", "tr", "ts", "tt", "tw", "ty",
    "ug", "uk", "ur", "uz",
    "ve", "vi", "vo",
    "wa", "wo",
    "xh",
    "yi", "yo",
    "za", "zh", "zu",
];

/// Validate if a locale string is a valid ISO 639-1 code
pub fn is_valid_locale(locale: &str) -> bool {
    VALID_LOCALES.contains(&locale.to_lowercase().as_str())
}

/// Translation for an entity version
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityTranslation {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub entity_version_id: Uuid,
    pub locale: String,
    pub data: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
}

impl EntityTranslation {
    pub fn new(
        tenant_id: Uuid,
        entity_version_id: Uuid,
        locale: String,
        data: serde_json::Value,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            entity_version_id,
            locale,
            data,
            created_at: now,
            updated_at: now,
            created_by: None,
        }
    }

    pub fn collection_name() -> &'static str {
        "entity_translations"
    }
}

/// Translation for a category version
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryTranslation {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub category_version_id: Uuid,
    pub locale: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
}

impl CategoryTranslation {
    pub fn new(
        tenant_id: Uuid,
        category_version_id: Uuid,
        locale: String,
        name: String,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            category_version_id,
            locale,
            name,
            description: None,
            created_at: now,
            updated_at: now,
            created_by: None,
        }
    }

    pub fn collection_name() -> &'static str {
        "category_translations"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_locales() {
        assert!(is_valid_locale("en"));
        assert!(is_valid_locale("EN"));
        assert!(is_valid_locale("fr"));
        assert!(is_valid_locale("de"));
        assert!(is_valid_locale("es"));
        assert!(is_valid_locale("zh"));
        assert!(is_valid_locale("ja"));
    }

    #[test]
    fn test_invalid_locales() {
        assert!(!is_valid_locale(""));
        assert!(!is_valid_locale("xyz"));
        assert!(!is_valid_locale("english"));
        assert!(!is_valid_locale("en-US"));
    }

    #[test]
    fn test_entity_translation_new() {
        let tenant_id = Uuid::new_v4();
        let version_id = Uuid::new_v4();
        let data = serde_json::json!({"title": "Hello", "content": "World"});

        let translation = EntityTranslation::new(
            tenant_id,
            version_id,
            "fr".to_string(),
            data.clone(),
        );

        assert_eq!(translation.tenant_id, tenant_id);
        assert_eq!(translation.entity_version_id, version_id);
        assert_eq!(translation.locale, "fr");
        assert_eq!(translation.data, data);
    }

    #[test]
    fn test_category_translation_new() {
        let tenant_id = Uuid::new_v4();
        let version_id = Uuid::new_v4();

        let translation = CategoryTranslation::new(
            tenant_id,
            version_id,
            "de".to_string(),
            "Kategorie".to_string(),
        );

        assert_eq!(translation.tenant_id, tenant_id);
        assert_eq!(translation.category_version_id, version_id);
        assert_eq!(translation.locale, "de");
        assert_eq!(translation.name, "Kategorie");
    }
}
