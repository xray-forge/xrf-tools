//! Preferences the backend keeps between runs, separate from the page's local storage.

mod preference_key;
mod preference_store;
mod preferences;

pub use preference_key::PreferenceKey;
pub use preferences::Preferences;
