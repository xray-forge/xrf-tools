use std::borrow::Cow;

use crate::volume::ArchiveDescriptor;

/// How one volume names its entries in a project ([`ArchiveDescriptor::join_entry_name`]), decided once per volume where
/// its prefix decides it: every entry of a volume whose prefix is whole directories takes the same name prefix.
///
/// A name is where the engine registers the entry seen from gamedata: the registered path with the gamedata directory
/// removed, or behind `$fs_root$\` elsewhere.
pub(crate) enum ArchiveEntryNaming {
  /// Mounted at gamedata itself, as nearly every volume is: each name is the authored one.
  Authored,
  /// Mounted at whole directories below gamedata or outside it: one prefix, ending in a separator, before every
  /// authored name.
  Prefixed(String),
  /// Mounted at `$fs_root$` itself, or at a prefix not ending in one separator, which runs into each name: each
  /// registered path decides alone whether it lies in gamedata. Holds the prefix, in lower case.
  Joined(String),
}

impl ArchiveEntryNaming {
  /// How `volume` names its entries, from what it puts before them ([`ArchiveDescriptor::mount_prefix`]).
  pub(crate) fn of(volume: &ArchiveDescriptor) -> Self {
    // Spelled in lower case, as the engine folds every registered path, so two volumes whose entry points differ only
    // in case name one entry alike.
    let prefix: String = volume.mount_prefix.to_lowercase();

    if !Self::is_whole_directories(&prefix) {
      return Self::Joined(prefix);
    }

    match Self::find_below_gamedata(&prefix) {
      Some("") => Self::Authored,
      Some(below) => Self::Prefixed(below.to_owned()),
      None => Self::Prefixed(format!("{}\\{prefix}", ArchiveDescriptor::FS_ROOT_ALIAS)),
    }
  }

  /// The name one entry authored as `authored_name` is listed under.
  pub(crate) fn name<'a>(&self, authored_name: &'a str) -> Cow<'a, str> {
    match self {
      Self::Authored => Cow::Borrowed(authored_name),
      Self::Prefixed(prefix) => Cow::Owned(format!("{prefix}{authored_name}")),
      // Nothing to join at `$fs_root$` itself, so an entry under gamedata keeps a tail of its authored name.
      Self::Joined(prefix) if prefix.is_empty() => match Self::find_below_gamedata(authored_name) {
        Some(below) if !below.is_empty() => Cow::Borrowed(below),
        _ => Cow::Owned(format!("{}\\{authored_name}", ArchiveDescriptor::FS_ROOT_ALIAS)),
      },
      Self::Joined(prefix) => {
        let registered: String = format!("{prefix}{authored_name}");

        Cow::Owned(match Self::find_below_gamedata(&registered) {
          Some(below) if !below.is_empty() => below.to_owned(),
          _ => format!("{}\\{registered}", ArchiveDescriptor::FS_ROOT_ALIAS),
        })
      }
    }
  }

  /// Whether a prefix is empty-free whole directories, each ending in one separator, so it decides every name alike.
  fn is_whole_directories(prefix: &str) -> bool {
    prefix.ends_with('\\') && !prefix.starts_with('\\') && !prefix.contains("\\\\")
  }

  /// The part of a registered path below the gamedata directory, compared without case, or `None` where it does not
  /// lie there. A tail opening with another separator is a doubled one, which no gamedata lookup spells.
  fn find_below_gamedata(registered: &str) -> Option<&str> {
    let (first, below) = registered.split_once(['\\', '/'])?;

    (first.eq_ignore_ascii_case(ArchiveDescriptor::GAMEDATA_DIRECTORY) && !below.starts_with(['\\', '/']))
      .then_some(below)
  }
}

#[cfg(test)]
mod tests {
  use super::ArchiveEntryNaming;

  /// The name a volume whose prefix runs into its names gives one entry.
  fn name(prefix: &str, authored_name: &str) -> String {
    ArchiveEntryNaming::Joined(prefix.to_lowercase())
      .name(authored_name)
      .into_owned()
  }

  #[test]
  fn a_prefix_running_into_the_name_can_still_land_in_gamedata() {
    // `$fs_root$\game` and `data\configs\system.ltx` register at `gamedata\configs\system.ltx`.
    assert_eq!(name("game", "data\\configs\\system.ltx"), "configs\\system.ltx");
    assert_eq!(
      name("gamedata", "configs\\system.ltx"),
      "$fs_root$\\gamedataconfigs\\system.ltx"
    );
  }

  #[test]
  fn a_doubled_separator_is_no_gamedata_path() {
    assert_eq!(
      name("gamedata\\\\", "configs\\system.ltx"),
      "$fs_root$\\gamedata\\\\configs\\system.ltx"
    );
  }

  #[test]
  fn the_fs_root_names_each_entry_by_its_own_place() {
    assert_eq!(name("", "Gamedata\\configs\\system.ltx"), "configs\\system.ltx");
    assert_eq!(name("", "bin\\xrcore.dll"), "$fs_root$\\bin\\xrcore.dll");
    assert_eq!(name("", "gamedata\\"), "$fs_root$\\gamedata\\");
  }
}
