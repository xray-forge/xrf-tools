use xrf_extension::XrayExtension;
use xrf_ltx::Ltx;

/// Character files the engine loads, as `system.ltx` lists them in `[profiles]`: `specific_characters_files` and
/// `files`, each a name under the gameplay prefix without `.xml`. The engine reads only these, in list order
/// (`CXML_IdToIndex::InitInternal`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CharacterListedFiles {
  /// Character descriptions (`specific_characters_files`) in list order.
  pub characters: Vec<String>,
  /// Profile lists (`files`) in list order.
  pub profiles: Vec<String>,
}

impl CharacterListedFiles {
  const PROFILES_SECTION: &'static str = "profiles";
  const FILES_KEY: &'static str = "files";
  const CHARACTERS_FILES_KEY: &'static str = "specific_characters_files";

  /// Reads the lists from a resolved `system.ltx`; `None` when it has neither. A missing list is empty, as in the
  /// engine.
  pub fn from_system_ltx(system: &Ltx) -> Option<Self> {
    let list = |key: &str| -> Option<Vec<String>> {
      system
        .section(Self::PROFILES_SECTION)
        .and_then(|section| section.get(key))
        .map(Self::split_list)
    };
    let characters: Option<Vec<String>> = list(Self::CHARACTERS_FILES_KEY);
    let profiles: Option<Vec<String>> = list(Self::FILES_KEY);

    (characters.is_some() || profiles.is_some()).then(|| Self {
      characters: characters.unwrap_or_default(),
      profiles: profiles.unwrap_or_default(),
    })
  }

  /// Splits a list value as the engine does: comma separated, trimmed, empty names skipped.
  pub fn split_list(value: &str) -> Vec<String> {
    value
      .split(',')
      .map(str::trim)
      .filter(|name| !name.is_empty())
      .map(str::to_owned)
      .collect()
  }

  /// Returns the logical path of a listed name: `<prefix>\<name>.xml`.
  pub fn resolve_logical_path(prefix: &str, name: &str) -> String {
    format!("{prefix}\\{name}.{}", XrayExtension::Xml)
  }
}
