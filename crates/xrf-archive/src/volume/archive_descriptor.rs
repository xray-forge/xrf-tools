use std::borrow::Cow;
use std::path::{Path, PathBuf};

use serde::Serialize;
use xray_archive::ArchiveMetadata;

use crate::volume::{ArchiveEntryNaming, ArchiveVolumeFormat};

/// One volume of a set: its file, mount prefix and totals.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveDescriptor {
  /// Volume file creation time in Unix milliseconds, when the filesystem reports one.
  pub created_at: Option<u64>,
  /// Volume file modification time in Unix milliseconds, when the filesystem reports one.
  pub modified_at: Option<u64>,
  /// Rows in the volume's own name table, before merging.
  pub entries: usize,
  /// Layout of the volume file, taken from its extension.
  pub format: ArchiveVolumeFormat,
  /// Directory the volume unpacks under: the `[header] entry_point` of a `.db` volume without its alias, or the mount
  /// prefix of an `.xrfdb` one.
  pub output_root_path: PathBuf,
  /// Prefix the engine puts before every entry name under `$fs_root$`, with backslashes
  /// ([`ArchiveMetadata::resolve_mount_prefix`]).
  ///
  /// It is the entry point without its alias, or `gamedata\` for the `gamedata` literal and volumes without metadata.
  /// Unlike `output_root_path`, it tells a volume without metadata from an entry point of `$fs_root$\`.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub mount_prefix: String,
  /// Path of the volume file.
  pub path: PathBuf,
  /// Stored bytes of the volume's entries, before merging.
  pub size_compressed: u64,
  /// Unpacked bytes of the volume's entries, before merging.
  pub size_real: u64,
}

impl ArchiveDescriptor {
  /// Default gamedata directory under `$fs_root$`, where volumes without metadata register entries.
  pub const GAMEDATA_DIRECTORY: &'static str = ArchiveMetadata::GAMEDATA_DIRECTORY;

  /// Alias prefixing entry names registered outside [`Self::GAMEDATA_DIRECTORY`].
  pub const FS_ROOT_ALIAS: &'static str = "$fs_root$";

  /// Returns whether the extension of a path is `.db*`, `.xdb*` or `.xrfdb*`, ignoring case.
  pub fn is_volume_path(path: impl AsRef<Path>) -> bool {
    ArchiveVolumeFormat::of_path(path).is_some()
  }

  /// Returns the path relative to `$fs_root$` where the engine registers an entry: the mount prefix plus the authored
  /// name (`CLocatorAPI::ProcessArchive`).
  pub fn join_registered_path(&self, authored_name: &str) -> String {
    let mut registered: String = String::with_capacity(self.mount_prefix.len() + authored_name.len());

    // ASCII only, as `CLocatorAPI::Register` lowercases the path with `xr_fs_strlwr` in the "C" locale.
    registered.extend(
      self
        .mount_prefix
        .chars()
        .map(|character| character.to_ascii_lowercase()),
    );
    registered.push_str(authored_name);

    registered
  }

  /// Returns an entry's project name: its path below [`Self::GAMEDATA_DIRECTORY`], or its registered path behind
  /// [`Self::FS_ROOT_ALIAS`] when outside gamedata.
  pub fn join_entry_name<'a>(&self, authored_name: &'a str) -> Cow<'a, str> {
    ArchiveEntryNaming::of(self).name(authored_name)
  }

  /// Returns the unpacked bytes of the volume's entries, before merging.
  pub fn get_real_size(&self) -> u64 {
    self.size_real
  }

  /// Returns the stored bytes of the volume's entries, before merging.
  pub fn get_compressed_size(&self) -> u64 {
    self.size_compressed
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use super::{ArchiveDescriptor, ArchiveVolumeFormat};

  #[test]
  fn recognizes_volume_extensions_without_case() {
    assert!(ArchiveDescriptor::is_volume_path("game.db0"));
    assert!(ArchiveDescriptor::is_volume_path("GAME.DB0"));
    assert!(ArchiveDescriptor::is_volume_path("mod.xdb1"));
    assert!(ArchiveDescriptor::is_volume_path("game.xrfdb0"));
    assert!(!ArchiveDescriptor::is_volume_path("readme.txt"));
    assert!(!ArchiveDescriptor::is_volume_path("noextension"));
  }

  fn mounted_at(mount_prefix: &str) -> ArchiveDescriptor {
    ArchiveDescriptor {
      created_at: None,
      modified_at: None,
      entries: 0,
      format: ArchiveVolumeFormat::Db,
      output_root_path: PathBuf::new(),
      mount_prefix: String::from(mount_prefix),
      path: PathBuf::from("a.db0"),
      size_compressed: 0,
      size_real: 0,
    }
  }

  #[test]
  fn registers_an_entry_behind_its_mount_prefix() {
    assert_eq!(
      mounted_at("gamedata\\configs\\").join_registered_path("system.ltx"),
      "gamedata\\configs\\system.ltx"
    );
    assert_eq!(
      mounted_at("Levels\\").join_registered_path("l01_escape\\level"),
      "levels\\l01_escape\\level"
    );
    assert_eq!(
      mounted_at("gamedata").join_registered_path("configs\\system.ltx"),
      "gamedataconfigs\\system.ltx",
      "an entry point without a trailing separator is concatenated, as the engine concatenates it"
    );
  }

  #[test]
  fn folds_only_ascii_letters_of_the_mount_prefix() {
    // `CLocatorAPI::Register` lowercases the path with `xr_fs_strlwr`, which folds only ASCII in the "C" locale.
    assert_eq!(
      mounted_at("Моды\\Levels\\").join_registered_path("l01_escape\\level"),
      "Моды\\levels\\l01_escape\\level"
    );
  }

  #[test]
  fn registers_an_entry_of_the_fs_root_as_authored() {
    let volume: ArchiveDescriptor = mounted_at("");

    assert_eq!(
      volume.join_registered_path("gamedata\\configs\\system.ltx"),
      "gamedata\\configs\\system.ltx"
    );
    assert_eq!(volume.join_registered_path("bin\\xrcore.dll"), "bin\\xrcore.dll");
  }

  #[test]
  fn names_an_entry_registered_in_gamedata_by_its_path_there() {
    assert_eq!(
      mounted_at("gamedata\\").join_entry_name("configs\\system.ltx"),
      "configs\\system.ltx"
    );
    assert_eq!(
      mounted_at("Gamedata\\configs\\").join_entry_name("system.ltx"),
      "configs\\system.ltx"
    );
    assert_eq!(
      mounted_at("gamedata\\configs").join_entry_name("system.ltx"),
      "configssystem.ltx",
      "a prefix without a trailing separator joins the name"
    );
    assert_eq!(
      mounted_at("gamedata\\Configs\\").join_entry_name("System.ltx"),
      "configs\\System.ltx",
      "the mount folded as the engine folds it, the authored name as written"
    );
    assert_eq!(
      mounted_at("").join_entry_name("gamedata\\configs\\system.ltx"),
      "configs\\system.ltx",
      "an fs_root volume naming a gamedata path registers inside it"
    );
    assert_eq!(
      mounted_at("gamedata\\").join_entry_name("configs\\"),
      "configs\\",
      "a directory row too"
    );
  }

  #[test]
  fn names_an_entry_registered_outside_gamedata_behind_the_fs_root() {
    assert_eq!(
      mounted_at("levels\\").join_entry_name("l01_escape\\level"),
      "$fs_root$\\levels\\l01_escape\\level"
    );
    assert_eq!(
      mounted_at("gamedata").join_entry_name("configs\\system.ltx"),
      "$fs_root$\\gamedataconfigs\\system.ltx",
      "`$fs_root$\\gamedata` without a trailing separator registers outside gamedata"
    );
    assert_eq!(
      mounted_at("").join_entry_name("bin\\xrcore.dll"),
      "$fs_root$\\bin\\xrcore.dll"
    );
    assert_eq!(
      mounted_at("").join_entry_name("gamedata\\"),
      "$fs_root$\\gamedata\\",
      "the gamedata directory's own row is no path below it"
    );
  }

  #[test]
  fn recognizes_a_volume_whose_whole_name_is_its_extension() {
    assert!(ArchiveDescriptor::is_volume_path("db/.db0"));
    assert!(ArchiveDescriptor::is_volume_path(".xdb1"));

    // A dot in a directory name is not an extension of the file.
    assert!(!ArchiveDescriptor::is_volume_path("game.db0/header"));
  }
}
