//! Verification of translation sources: ids without text in a language, and text the game would refuse or show wrong.

pub(crate) mod translation_verifier;
pub(crate) mod translation_verify_language_summary;
pub(crate) mod translation_verify_options;
pub(crate) mod translation_verify_result;

#[cfg(test)]
mod tests;
