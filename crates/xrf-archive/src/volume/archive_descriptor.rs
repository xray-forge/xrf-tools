use std::borrow::Cow;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::volume::{ArchiveEntryNaming, ArchiveVolumeFormat};

/// One volume of a set: where it is, where it mounts, and what it holds, counted at read time.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveDescriptor {
  /// Volume file creation time in Unix milliseconds, when the filesystem reports one.
  pub created_at: Option<u64>,
  /// Volume file modification time in Unix milliseconds, when the filesystem reports one.
  pub modified_at: Option<u64>,
  /// Entries this volume's name table holds, before any merge shadows one of them.
  pub entries: usize,
  /// How the volume file is laid out, which its extension says.
  pub format: ArchiveVolumeFormat,
  /// Root the volume unpacks under: a `.db` volume's `[header] entry_point` with its alias stripped, an `.xrfdb`
  /// volume's mount prefix.
  pub output_root_path: PathBuf,
  /// Backslash prefix the engine puts before every entry name under `$fs_root$`
  /// (`ArchiveMetadata::resolve_mount_prefix`). It is the entry point without its alias, or `gamedata\` for the
  /// `gamedata` literal and volumes without metadata. Unlike `output_root_path`, it tells a volume without metadata
  /// from an entry point of `$fs_root$\`. An `.xrfdb` volume records it as it stands here.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub mount_prefix: String,
  /// The volume file this descriptor was read from.
  pub path: PathBuf,
  /// Bytes this volume's entries occupy as stored, summed while its name table was read.
  pub size_compressed: u64,
  /// Bytes this volume's entries occupy once unpacked, summed while its name table was read.
  pub size_real: u64,
}

impl ArchiveDescriptor {
  /// Default gamedata directory under `$fs_root$`, where volumes without metadata register entries.
  pub const GAMEDATA_DIRECTORY: &'static str = "gamedata";

  /// Alias prefixing entry names registered outside [`Self::GAMEDATA_DIRECTORY`].
  pub const FS_ROOT_ALIAS: &'static str = "$fs_root$";

  /// Whether a path names an archive volume of either format by its extension alone, matching `.db*`, `.xdb*` and
  /// `.xrfdb*` without case.
  pub fn is_volume_path(path: impl AsRef<Path>) -> bool {
    ArchiveVolumeFormat::of_path(path).is_some()
  }

  /// Returns the path relative to `$fs_root$` where the engine registers an entry: the mount prefix plus the authored
  /// name (`CLocatorAPI::ProcessArchive`).
  pub fn join_registered_path(&self, authored_name: &str) -> String {
    let mut registered: String = String::with_capacity(self.mount_prefix.len() + authored_name.len());

    // ASCII only, as `CLocatorAPI::Register` lowers the path with `xr_fs_strlwr` in the "C" locale.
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

  /// Bytes this volume's entries occupy once unpacked.
  pub fn get_real_size(&self) -> u64 {
    self.size_real
  }

  /// Bytes this volume's entries occupy as stored.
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
    // `CLocatorAPI::Register` lowers the registered path with `xr_fs_strlwr`, which folds only ASCII in the "C" locale.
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

    // A dot in a directory name is still not the extension of an extensionless file.
    assert!(!ArchiveDescriptor::is_volume_path("game.db0/header"));
  }
}
