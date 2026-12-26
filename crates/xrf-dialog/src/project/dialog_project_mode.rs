use serde::{Deserialize, Serialize};
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_vfs::{XrayRoots, XraySearch};

/// Layout a dialog project is read with, which decides only where the text sits.
///
/// Both layouts keep the dialogs under one logical prefix. The default is `Gamedata`, unlike `TranslationProjectMode`,
/// because dialog tools mostly read shipped game data.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum DialogProjectMode {
  /// Shipped gamedata, with text in `configs\text\<language>`.
  #[default]
  Gamedata,
  /// XRF sources, with text in `translations`, as JSON files carrying every language.
  Source,
}

impl DialogProjectMode {
  /// Logical prefix of the dialog XML in both layouts.
  pub const DIALOGS_PREFIX: &'static str = r"configs\gameplay";

  /// Mounts roots only to detect their layout; use [`Self::detect_in`] when they are already mounted.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted.
  pub fn detect(roots: &XrayRoots) -> XrfResult<Self> {
    Ok(Self::detect_in(&roots.to_search_plan()?.open()?))
  }

  /// Suggests the layout of mounted roots: `Source` when the `translations` prefix holds JSON, otherwise `Gamedata`.
  ///
  /// Only a suggestion: a project opens in the mode the caller passes, since the layouts read and write different
  /// files.
  pub fn detect_in(search: &XraySearch) -> Self {
    let Ok(translations) = search.clone().with_prefix(Self::Source.get_translations_prefix()) else {
      return Self::Gamedata;
    };

    let has_json: bool = translations
      .list_files()
      .iter()
      .any(|asset| asset.get_logical_path().has_extension(XrayExtension::Json));

    if has_json { Self::Source } else { Self::Gamedata }
  }

  /// Returns the logical prefix of the dialog text.
  pub const fn get_translations_prefix(&self) -> &'static str {
    match self {
      Self::Source => "translations",
      Self::Gamedata => r"configs\text",
    }
  }
}
