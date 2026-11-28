use xrf_extension::XrayExtension;
use xrf_ltx::Ltx;

/// The character files the engine loads, named as `system.ltx` lists them: `specific_characters_files` and `files` of
/// `[profiles]`, each a name under the gameplay prefix without its `.xml`.
///
/// `CXML_IdToIndex::InitInternal` reads these and only these, in list order, so a file the lists leave out declares
/// nothing to the engine whatever its name.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CharacterListedFiles {
  /// The character descriptions, `specific_characters_files`, in list order.
  pub characters: Vec<String>,
  /// The profile lists, `files`, in list order.
  pub profiles: Vec<String>,
}

impl CharacterListedFiles {
  const PROFILES_SECTION: &'static str = "profiles";
  const FILES_KEY: &'static str = "files";
  const CHARACTERS_FILES_KEY: &'static str = "specific_characters_files";

  /// The lists a resolved `system.ltx` holds, or `None` for one listing neither. A list it leaves out is empty, as the
  /// engine reads it.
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

  /// Splits one list value the way the engine reads it: comma separated, each name trimmed, empty names skipped.
  pub fn split_list(value: &str) -> Vec<String> {
    value
      .split(',')
      .map(str::trim)
      .filter(|name| !name.is_empty())
      .map(str::to_owned)
      .collect()
  }

  /// The logical path the engine opens a listed name at: `<prefix>\<name>.xml`.
  pub fn resolve_logical_path(prefix: &str, name: &str) -> String {
    format!("{prefix}\\{name}.{}", XrayExtension::Xml)
  }
}
