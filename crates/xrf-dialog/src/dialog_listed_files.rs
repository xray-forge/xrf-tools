use xrf_character::CharacterListedFiles;
use xrf_ltx::Ltx;

/// Dialog and partner files the engine loads, as `system.ltx` lists them: `[dialogs]` and `[info_portions]` `files`,
/// and the character files of `[profiles]`. The engine reads only these, in list order
/// (`CXML_IdToIndex::InitInternal`).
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

  /// The lists a resolved `system.ltx` holds, or `None` for one listing none, such as a mod carrying only part of a
  /// game. A list it leaves out is empty, as the engine reads it.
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

  /// Splits one list value the way the engine reads it: comma separated, each name trimmed, empty names skipped.
  pub fn split_list(value: &str) -> Vec<String> {
    CharacterListedFiles::split_list(value)
  }

  /// The logical path the engine opens a listed name at: `<prefix>\<name>.xml`.
  pub fn resolve_logical_path(prefix: &str, name: &str) -> String {
    CharacterListedFiles::resolve_logical_path(prefix, name)
  }

  /// Whether a logical path is one of the listed dialog files, matched as the case-insensitive file system the engine
  /// opens them on does.
  pub fn is_dialog_file(&self, prefix: &str, logical_path: &str) -> bool {
    Self::contains(&self.dialogs, prefix, logical_path)
  }

  /// Whether a logical path is one of the listed info portion files.
  pub fn is_info_portion_file(&self, prefix: &str, logical_path: &str) -> bool {
    Self::contains(&self.info_portions, prefix, logical_path)
  }

  /// Whether a logical path is one of the listed character, profile or info portion files.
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
