use crate::volume::ArchiveDescriptor;

/// Gamedata location under `$fs_root$`, which decides what a `$game_data$` lookup reaches.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchiveDataRoot {
  /// Lower-case backslash path below `$fs_root$`, empty when gamedata is `$fs_root$`; `None` when gamedata lies outside
  /// it.
  below_fs_root: Option<String>,
}

impl ArchiveDataRoot {
  /// Creates gamedata at `directory` below `$fs_root$`, with either separator, compared with ASCII letters folded.
  pub fn at(directory: &str) -> Self {
    let directory: String = directory
      .split(['\\', '/'])
      .filter(|part| !part.is_empty())
      .collect::<Vec<&str>>()
      .join("\\")
      .to_ascii_lowercase();

    Self {
      below_fs_root: Some(directory),
    }
  }

  /// Creates gamedata outside `$fs_root$`, below which no archived entry lies.
  pub fn outside() -> Self {
    Self { below_fs_root: None }
  }

  /// Returns the part of `registered` below this root, empty for the root itself. `None` when it lies elsewhere or is
  /// not spellable ([`Self::is_spelled`]); directories compare with ASCII letters folded.
  pub fn find_below<'a>(&self, registered: &'a str) -> Option<&'a str> {
    let directory: &str = self.below_fs_root.as_deref()?;
    let mut rest: &str = registered;

    for part in directory.split('\\').filter(|part| !part.is_empty()) {
      let (first, tail) = rest.split_once(['\\', '/'])?;

      if !first.to_ascii_lowercase().eq(part) {
        return None;
      }

      rest = tail;
    }

    (rest.is_empty() || Self::is_spelled(rest)).then_some(rest)
  }

  /// Returns whether a lookup can spell `path`: no leading or doubled separator, no `.` or `..` component, and no `:`.
  /// One trailing separator is allowed for a directory.
  pub fn is_spelled(path: &str) -> bool {
    // By bytes: every character it judges is ASCII, which no byte of a longer UTF-8 sequence can equal. It runs for
    // every entry a volume names, where a `str` split by two separators decodes each character on the way.
    let path: &[u8] = path.as_bytes();
    let path: &[u8] = path
      .strip_suffix(b"\\")
      .or_else(|| path.strip_suffix(b"/"))
      .unwrap_or(path);

    !path.is_empty()
      && !path.contains(&b':')
      && path
        .split(|byte| matches!(byte, b'\\' | b'/'))
        .all(|part| !matches!(part, b"" | b"." | b".."))
  }

  /// Returns whether a volume with `mount_prefix` registers its entries at this root itself.
  pub fn is_mounted_at(&self, mount_prefix: &str) -> bool {
    self.find_below(mount_prefix) == Some("")
  }
}

impl Default for ArchiveDataRoot {
  /// Default gamedata location, where a volume without metadata registers its entries.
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
  fn a_declared_root_folds_only_ascii_letters() {
    // The engine's `xr_fs_strlwr` folds only ASCII, so `Данные` and `данные` are two directories to it.
    let root: ArchiveDataRoot = ArchiveDataRoot::at("Данные\\Sub\\");

    assert_eq!(root.find_below("Данные\\sub\\a.ltx"), Some("a.ltx"));
    assert_eq!(root.find_below("данные\\sub\\a.ltx"), None);
  }

  #[test]
  fn a_declared_root_holds_what_registers_below_it() {
    let root: ArchiveDataRoot = ArchiveDataRoot::at("Data\\Sub\\");

    assert_eq!(root.find_below("data\\sub\\configs\\x.ltx"), Some("configs\\x.ltx"));
    assert_eq!(root.find_below("data\\configs\\x.ltx"), None);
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
