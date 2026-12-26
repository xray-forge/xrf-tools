use std::borrow::Cow;

use crate::volume::{ArchiveDataRoot, ArchiveDescriptor};

/// Builds the project names of one volume's entries ([`ArchiveDescriptor::join_entry_name`]).
pub(crate) struct ArchiveEntryNaming {
  /// Mount prefix with ASCII letters lowercased, as the engine registers it.
  prefix: String,
  /// Prefix of every name when the mount prefix is whole directories, empty at gamedata itself; otherwise `None`.
  shared: Option<String>,
}

impl ArchiveEntryNaming {
  /// Creates the naming of `volume` from its mount prefix.
  pub(crate) fn of(volume: &ArchiveDescriptor) -> Self {
    let prefix: String = volume.mount_prefix.to_ascii_lowercase();
    let is_whole_directories: bool = prefix.ends_with('\\') && ArchiveDataRoot::is_spelled(&prefix);
    let shared: Option<String> = is_whole_directories.then(|| {
      ArchiveDataRoot::default().find_below(&prefix).map_or_else(
        || format!("{}\\{prefix}", ArchiveDescriptor::FS_ROOT_ALIAS),
        ToOwned::to_owned,
      )
    });

    Self { prefix, shared }
  }

  /// Returns the project name of an entry authored as `authored_name`.
  pub(crate) fn name<'a>(&self, authored_name: &'a str) -> Cow<'a, str> {
    if let Some(shared) = &self.shared
      && ArchiveDataRoot::is_spelled(authored_name)
    {
      return if shared.is_empty() {
        Cow::Borrowed(authored_name)
      } else {
        Cow::Owned(format!("{shared}{authored_name}"))
      };
    }

    // Mounted at `$fs_root$`, so a name below gamedata is the end of the authored name and needs no allocation.
    if self.prefix.is_empty() {
      return match ArchiveDataRoot::default().find_below(authored_name) {
        Some(below) if !below.is_empty() => Cow::Borrowed(below),
        _ => Cow::Owned(format!("{}\\{authored_name}", ArchiveDescriptor::FS_ROOT_ALIAS)),
      };
    }

    let registered: String = format!("{}{authored_name}", self.prefix);

    Cow::Owned(match ArchiveDataRoot::default().find_below(&registered) {
      Some(below) if !below.is_empty() => below.to_owned(),
      _ => format!("{}\\{registered}", ArchiveDescriptor::FS_ROOT_ALIAS),
    })
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use super::ArchiveEntryNaming;
  use crate::volume::{ArchiveDescriptor, ArchiveVolumeFormat};

  fn name(prefix: &str, authored_name: &str) -> String {
    let volume: ArchiveDescriptor = ArchiveDescriptor {
      created_at: None,
      modified_at: None,
      entries: 0,
      format: ArchiveVolumeFormat::Db,
      output_root_path: PathBuf::new(),
      mount_prefix: String::from(prefix),
      path: PathBuf::from("a.db0"),
      size_compressed: 0,
      size_real: 0,
    };

    ArchiveEntryNaming::of(&volume).name(authored_name).into_owned()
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
    assert_eq!(
      name("gamedata\\", "\\configs\\system.ltx"),
      "$fs_root$\\gamedata\\\\configs\\system.ltx",
      "an authored name opening with a separator doubles the volume's"
    );
  }

  #[test]
  fn the_fs_root_names_each_entry_by_its_own_place() {
    assert_eq!(name("", "Gamedata\\configs\\system.ltx"), "configs\\system.ltx");
    assert_eq!(name("", "bin\\xrcore.dll"), "$fs_root$\\bin\\xrcore.dll");
    assert_eq!(name("", "gamedata\\"), "$fs_root$\\gamedata\\");
  }
}
