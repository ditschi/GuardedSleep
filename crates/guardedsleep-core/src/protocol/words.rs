//! String-valued fields with a fixed vocabulary.

use serde_json::{Map, Value};

/// A word of a fixed vocabulary as it appears in a string-valued field.
pub(super) trait WireWord: Sized {
    fn from_word(word: &str) -> Option<Self>;
}

/// An optional word: absent or an unknown word is `Some(None)` (a newer peer may add words), a
/// value that is not a string rejects the message (`None`).
pub(super) fn opt_word<T: WireWord>(o: &Map<String, Value>, key: &str) -> Option<Option<T>> {
    match o.get(key) {
        None => Some(None),
        Some(v) => Some(T::from_word(v.as_str()?)),
    }
}

/// Like [`opt_word`], but an unknown word is as wrong as a value of another type.
pub(super) fn strict_word<T: WireWord>(o: &Map<String, Value>, key: &str) -> Option<Option<T>> {
    match o.get(key) {
        None => Some(None),
        Some(v) => T::from_word(v.as_str()?).map(Some),
    }
}
