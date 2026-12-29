pub use crate::prelude::*;

/// Language of the wording Leal puts on wallet passes. Send null for the default, English. Changing it refreshes installed passes without notifying customers
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpdateCardsRequestCardPassLanguage {
    En,
    De,
    Es,
    Fr,
    It,
    Ja,
    Pt,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UpdateCardsRequestCardPassLanguage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::En => serializer.serialize_str("en"),
            Self::De => serializer.serialize_str("de"),
            Self::Es => serializer.serialize_str("es"),
            Self::Fr => serializer.serialize_str("fr"),
            Self::It => serializer.serialize_str("it"),
            Self::Ja => serializer.serialize_str("ja"),
            Self::Pt => serializer.serialize_str("pt"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UpdateCardsRequestCardPassLanguage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "en" => Ok(Self::En),
            "de" => Ok(Self::De),
            "es" => Ok(Self::Es),
            "fr" => Ok(Self::Fr),
            "it" => Ok(Self::It),
            "ja" => Ok(Self::Ja),
            "pt" => Ok(Self::Pt),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UpdateCardsRequestCardPassLanguage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::En => write!(f, "en"),
            Self::De => write!(f, "de"),
            Self::Es => write!(f, "es"),
            Self::Fr => write!(f, "fr"),
            Self::It => write!(f, "it"),
            Self::Ja => write!(f, "ja"),
            Self::Pt => write!(f, "pt"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
