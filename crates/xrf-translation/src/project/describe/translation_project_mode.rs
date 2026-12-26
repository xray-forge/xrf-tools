use serde::{Deserialize, Serialize};
use xrf_error::XrfResult;
use xrf_vfs::{XrayRoots, XraySearch};

use crate::json::translation_source_name::TranslationSourceName;
use crate::language::translation_language::TranslationLanguage;
use crate::project::describe::translation_gamedata_reader::TranslationGamedataReader;

/// Layout of a translations root.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum TranslationProjectMode {
  /// XRF sources: multi-language JSON files, one per string table.
  #[default]
  Source,
  /// Shipped gamedata: `text\<language>\*.xml`, where the directory carries the language.
  Gamedata,
}

impl TranslationProjectMode {
  /// Returns the logical prefix of this layout's string tables.
  ///
  /// `DialogProjectMode` resolves dialog text with the same two prefixes, and must stay equal to these.
  pub const fn get_prefix(&self) -> &'static str {
    match self {
      Self::Source => "translations",
      Self::Gamedata => r"configs\text",
    }
  }

  /// Suggests the layout of roots, `Source` when nothing tells; the caller still chooses it.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted.
  pub fn detect(roots: &XrayRoots) -> XrfResult<Self> {
    Ok(Self::detect_in(&roots.to_search_plan()?.open()?))
  }

  /// Suggests the layout of roots that are already mounted.
  pub fn detect_in(search: &XraySearch) -> Self {
    if Self::has_source_files(search) {
      return Self::Source;
    }

    if Self::has_language_directory(search) {
      return Self::Gamedata;
    }

    Self::Source
  }

  /// Returns whether the roots hold multi-language JSON files, which only a source tree has.
  fn has_source_files(search: &XraySearch) -> bool {
    let Ok(sources) = search.clone().with_prefix(Self::Source.get_prefix()) else {
      return false;
    };

    sources
      .list_files()
      .iter()
      .any(|asset| TranslationSourceName::is_name(asset.get_logical_path().file_name()))
  }

  /// Returns whether the roots hold a text directory named after a known language.
  fn has_language_directory(search: &XraySearch) -> bool {
    search.list_children(Self::Gamedata.get_prefix()).is_ok_and(|listing| {
      listing.directories.iter().any(|name| {
        !name.eq_ignore_ascii_case(TranslationGamedataReader::MAP_DESC_DIRECTORY)
          && TranslationLanguage::from_str_single(name).is_ok()
      })
    })
  }
}
