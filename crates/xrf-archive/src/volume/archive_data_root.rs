use crate::volume::ArchiveDescriptor;

/// Where gamedata lies under `$fs_root$`, which decides what of an archive a `$game_data$` lookup reaches.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchiveDataRoot {
  /// Backslash-separated directory below `$fs_root$` in lower case, empty when `$game_data$` is `$fs_root$` itself;
  /// `None` when it lies outside `$fs_root$`, where no volume registers anything.
  below_fs_root: Option<String>,
}

impl ArchiveDataRoot {
  /// Gamedata at `directory`, a path below `$fs_root$` separated by either separator, compared as lower case.
  pub fn at(directory: &str) -> Self {
    let directory: String = directory
      .split(['\\', '/'])
      .filter(|part| !part.is_empty())
      .collect::<Vec<&str>>()
      .join("\\")
      .to_lowercase();

    Self {
      below_fs_root: Some(directory),
    }
  }

  /// Gamedata outside `$fs_root$`, so no archived entry lies below it.
  pub fn outside() -> Self {
    Self { below_fs_root: None }
  }

  /// The part of `registered`, a path relative to `$fs_root$` separated by either separator, that lies below this
  /// root: empty for the root itself, `None` where it lies elsewhere or is no path a lookup spells ([`Self::is_spelled`]).
  /// Directories compare as lower case, as the engine folds every registered path.
  pub fn find_below<'a>(&self, registered: &'a str) -> Option<&'a str> {
    let directory: &str = self.below_fs_root.as_deref()?;
    let mut rest: &str = registered;

    for part in directory.split('\\').filter(|part| !part.is_empty()) {
      let (first, tail) = rest.split_once(['\\', '/'])?;

      if !first.chars().flat_map(char::to_lowercase).eq(part.chars()) {
        return None;
      }

      rest = tail;
    }

    (rest.is_empty() || Self::is_spelled(rest)).then_some(rest)
  }

  /// Whether `path` is one a lookup can spell, one trailing separator aside for a directory: a separator neither opening
  /// it nor doubled, no `.` or `..` component (the engine joins paths as text, so a lookup never resolves one into the
  /// registered name), and no `:`, which no X-Ray path holds.
  pub fn is_spelled(path: &str) -> bool {
    let path: &str = path.strip_suffix(['\\', '/']).unwrap_or(path);

    !path.is_empty()
      && path
        .split(['\\', '/'])
        .all(|part| !matches!(part, "" | "." | "..") && !part.contains(':'))
  }

  /// Whether a volume putting `mount_prefix` before its entry names ([`ArchiveDescriptor::mount_prefix`]) registers
  /// them at this root itself, so each authored name is its path below the root.
  pub fn is_mounted_at(&self, mount_prefix: &str) -> bool {
    self.find_below(mount_prefix) == Some("")
  }
}

impl Default for ArchiveDataRoot {
  /// Gamedata where the engine puts it unless an installation declares otherwise, and where a volume without metadata
  /// registers its entries.
  fn default() -> Self {
    Self::at(ArchiveDescriptor::GAMEDATA_DIRECTORY)
  }
}

#[cfg(test)]
mod tests {
  use super::ArchiveDataRoot;

  #[test]
  fn gamedata_holds_what_registers_below_it() {
    let root: ArchiveDataRoot = ArchiveDataRoot::default();

    assert_eq!(
      root.find_below("gamedata\\configs\\system.ltx"),
      Some("configs\\system.ltx")
    );
    assert_eq!(
      root.find_below("GameData/configs\\system.ltx"),
      Some("configs\\system.ltx")
    );
    assert_eq!(root.find_below("levels\\l01_escape\\level"), None);
    assert_eq!(
      root.find_below("gamedata_old\\a.ltx"),
      None,
      "a component prefix, not a string one"
    );
    assert_eq!(root.find_below("gamedataconfigs\\system.ltx"), None);
    assert_eq!(root.find_below("gamedata\\"), Some(""), "the root itself");
    assert_eq!(
      root.find_below("gamedata\\\\configs\\system.ltx"),
      None,
      "a doubled separator"
    );
    assert_eq!(
      root.find_below("gamedata\\configs\\\\system.ltx"),
      None,
      "a doubled separator further in"
    );
  }

  #[test]
  fn a_declared_root_holds_what_registers_below_it() {
    let root: ArchiveDataRoot = ArchiveDataRoot::at("Data\\Sub\\");

    assert_eq!(root.find_below("data\\sub\\configs\\x.ltx"), Some("configs\\x.ltx"));
    assert_eq!(root.find_below("data\\configs\\x.ltx"), None);
  }

  #[test]
  fn a_root_beyond_ascii_folds_as_it_is_stored() {
    let root: ArchiveDataRoot = ArchiveDataRoot::at("Данные");

    assert_eq!(root.find_below("ДАННЫЕ\\configs\\x.ltx"), Some("configs\\x.ltx"));
  }

  #[test]
  fn a_path_no_lookup_spells_lies_nowhere() {
    let root: ArchiveDataRoot = ArchiveDataRoot::default();

    for registered in [
      "gamedata\\configs\\..\\x.ltx",
      "gamedata\\.\\x.ltx",
      "gamedata\\a:b.ltx",
      "gamedata\\configs\\\\x.ltx",
    ] {
      assert_eq!(root.find_below(registered), None, "'{registered}'");
    }

    assert!(
      ArchiveDataRoot::is_spelled("configs\\"),
      "a directory row's trailing separator"
    );
    assert!(!ArchiveDataRoot::is_spelled(""));
  }

  #[test]
  fn the_fs_root_holds_everything_but_a_doubled_separator() {
    let root: ArchiveDataRoot = ArchiveDataRoot::at("");

    assert_eq!(root.find_below("bin\\xrcore.dll"), Some("bin\\xrcore.dll"));
    assert_eq!(root.find_below("\\bin\\xrcore.dll"), None);
    assert!(root.is_mounted_at(""));
  }

  #[test]
  fn outside_the_fs_root_holds_nothing() {
    assert_eq!(ArchiveDataRoot::outside().find_below("gamedata\\x.ltx"), None);
    assert!(!ArchiveDataRoot::outside().is_mounted_at("gamedata\\"));
  }

  #[test]
  fn a_volume_is_mounted_at_gamedata_only_at_the_directory_itself() {
    let root: ArchiveDataRoot = ArchiveDataRoot::default();

    assert!(root.is_mounted_at("gamedata\\"));
    assert!(root.is_mounted_at("GameData\\"));

    for prefix in ["gamedata", "gamedata\\configs\\", "", "levels\\", "gamedata\\\\"] {
      assert!(!root.is_mounted_at(prefix), "'{prefix}'");
    }
  }
}
