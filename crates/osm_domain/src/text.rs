use serde::{Deserialize, Deserializer, Serialize, de};
use thiserror::Error;

/// A short text typed by the organizer, such as a name or a city.
///
/// It is never blank and holds at most [`ShortText::MAX_CHARS`] characters.
///
/// # Examples
///
/// ```
/// use osm_domain::ShortText;
///
/// let city = ShortText::new(" Lyon ")?;
/// assert_eq!(city.as_str(), "Lyon");
/// # Ok::<(), osm_domain::ShortTextError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct ShortText(String);

/// An error returned when a text is not a valid [`ShortText`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ShortTextError {
    /// The text is blank.
    #[error("the text is blank")]
    Blank,
    /// The text has more than [`ShortText::MAX_CHARS`] characters.
    #[error("the text has more than {} characters", ShortText::MAX_CHARS)]
    TooLong,
}

impl ShortText {
    /// The maximum number of characters.
    pub const MAX_CHARS: usize = 100;

    /// Creates a text, replacing line breaks and repeated spaces with one space.
    ///
    /// # Errors
    ///
    /// Returns an error if the text is blank or too long.
    pub fn new(text: &str) -> Result<Self, ShortTextError> {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() {
            return Err(ShortTextError::Blank);
        }
        if text.chars().count() > Self::MAX_CHARS {
            return Err(ShortTextError::TooLong);
        }
        Ok(Self(text))
    }

    /// Returns the text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for ShortText {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(&String::deserialize(deserializer)?).map_err(de::Error::custom)
    }
}
