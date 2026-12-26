use xrf_character::CharacterListedFiles;
use xrf_ltx::Ltx;

/// Dialog and partner files `system.ltx` lists: `files` of `[dialogs]` and `[info_portions]`, and the character files
/// of `[profiles]`. The engine reads only these, in list order (`CXML_IdToIndex::InitInternal`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DialogListedFiles {
  pub dialogs: Vec<String>,
  pub characters: Vec<String>,
  pub profiles: Vec<String>,
  pub info_portions: Vec<String>,
}

impl DialogListedFiles {
  const DIALOGS_SECTION: &'static str = "dialogs";
  const INFO_PORTIONS_SECTION: &'static str = "info_portions";
  const FILES_KEY: &'static str = "files";

  /// Returns the lists of a resolved `system.ltx`, or `None` when it has none, as in a mod with only part of a game. A
  /// missing list is empty, as in the engine.
  pub fn from_system_ltx(system: &Ltx) -> Option<Self> {
    let list = |section: &str| -> Option<Vec<String>> {
      system
        .section(section)
        .and_then(|section| section.get(Self::FILES_KEY))
        .map(Self::split_list)
    };
    let dialogs: Option<Vec<String>> = list(Self::DIALOGS_SECTION);
    let info_portions: Option<Vec<String>> = list(Self::INFO_PORTIONS_SECTION);
    let characters: Option<CharacterListedFiles> = CharacterListedFiles::from_system_ltx(system);

    (dialogs.is_some() || info_portions.is_some() || characters.is_some()).then(|| {
      let characters: CharacterListedFiles = characters.unwrap_or_default();

      Self {
        dialogs: dialogs.unwrap_or_default(),
        characters: characters.characters,
        profiles: characters.profiles,
        info_portions: info_portions.unwrap_or_default(),
      }
    })
  }

  /// Splits a list value as the engine does: at commas, with names trimmed and empty ones skipped.
  pub fn split_list(value: &str) -> Vec<String> {
    CharacterListedFiles::split_list(value)
  }

  /// Returns the logical path of a listed name: `<prefix>\<name>.xml`.
  pub fn resolve_logical_path(prefix: &str, name: &str) -> String {
    CharacterListedFiles::resolve_logical_path(prefix, name)
  }

  /// Returns whether a logical path is a listed dialog file, ignoring case as the engine's file system does.
  pub fn is_dialog_file(&self, prefix: &str, logical_path: &str) -> bool {
    Self::contains(&self.dialogs, prefix, logical_path)
  }

  /// Returns whether a logical path is a listed info portion file.
  pub fn is_info_portion_file(&self, prefix: &str, logical_path: &str) -> bool {
    Self::contains(&self.info_portions, prefix, logical_path)
  }

  /// Returns whether a logical path is a listed character, profile or info portion file.
  pub fn is_partner_file(&self, prefix: &str, logical_path: &str) -> bool {
    [&self.characters, &self.profiles, &self.info_portions]
      .into_iter()
      .any(|names| Self::contains(names, prefix, logical_path))
  }

  fn contains(names: &[String], prefix: &str, logical_path: &str) -> bool {
    names
      .iter()
      .any(|name| Self::resolve_logical_path(prefix, name).eq_ignore_ascii_case(logical_path))
  }
}
