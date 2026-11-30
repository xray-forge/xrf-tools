use std::borrow::Cow;

use crate::volume::ArchiveDescriptor;

/// How one volume names its entries in a project ([`ArchiveDescriptor::join_entry_name`]), decided once per volume:
/// every entry of a volume mounted anywhere but `$fs_root$` itself takes the same prefix.
pub(crate) enum ArchiveEntryNaming {
  /// Mounted at gamedata itself, as nearly every volume is: each name is the authored one.
  Authored,
  /// Mounted below gamedata or outside it: one prefix, ending in a separator, before every authored name.
  Prefixed(String),
  /// Mounted at `$fs_root$` itself: each authored name decides whether it lies in gamedata.
  PerEntry,
}

impl ArchiveEntryNaming {
  /// How `volume` names its entries, from where it mounts.
  pub(crate) fn of(volume: &ArchiveDescriptor) -> Self {
    let mut directories = volume.mount_root.split('\\').filter(|directory| !directory.is_empty());

    let Some(first) = directories.next() else {
      return Self::PerEntry;
    };

    // The mount spelled in lower case, as the engine folds every registered path, so two volumes whose entry points
    // differ only in case name one entry alike.
    let mut prefix: String = String::new();

    if !first.eq_ignore_ascii_case(ArchiveDescriptor::GAMEDATA_DIRECTORY) {
      prefix.push_str(ArchiveDescriptor::FS_ROOT_ALIAS);
      prefix.push('\\');
      prefix.extend(first.chars().flat_map(char::to_lowercase));
      prefix.push('\\');
    }

    for directory in directories {
      prefix.extend(directory.chars().flat_map(char::to_lowercase));
      prefix.push('\\');
    }

    if prefix.is_empty() {
      Self::Authored
    } else {
      Self::Prefixed(prefix)
    }
  }

  /// The name one entry authored as `authored_name` is listed under.
  pub(crate) fn name<'a>(&self, authored_name: &'a str) -> Cow<'a, str> {
    match self {
      Self::Authored => Cow::Borrowed(authored_name),
      Self::Prefixed(prefix) => Cow::Owned(format!("{prefix}{authored_name}")),
      Self::PerEntry => match authored_name.split_once(['\\', '/']) {
        Some((first, below))
          if first.eq_ignore_ascii_case(ArchiveDescriptor::GAMEDATA_DIRECTORY) && !below.is_empty() =>
        {
          Cow::Borrowed(below)
        }
        _ => Cow::Owned(format!("{}\\{authored_name}", ArchiveDescriptor::FS_ROOT_ALIAS)),
      },
    }
  }
}
