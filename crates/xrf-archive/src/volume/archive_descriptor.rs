use std::borrow::Cow;
use std::path::{Path, PathBuf};

use serde::Serialize;
use xrf_extension::get_path_extension;

use crate::volume::ArchiveEntryNaming;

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
  /// Root the volume unpacks under, from `[header] entry_point` with its alias stripped.
  pub output_root_path: PathBuf,
  /// What the engine puts before every one of this volume's entry names under `$fs_root$`, backslash separated: the
  /// entry point without its alias, which always stands for `$fs_root$` there, kept as written, or `gamedata\` for the
  /// `gamedata` literal and a volume without metadata (`ArchiveMetadata::resolve_mount_prefix`). Ends in a separator
  /// unless the entry point did not, in which case its last directory joins every name. Unlike `output_root_path`, it tells
  /// a volume without metadata apart from an entry point of `$fs_root$\` itself.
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
  /// The directory under `$fs_root$` the engine keeps its gamedata in unless an installation declares another, and where
  /// a volume without metadata registers its entries.
  pub const GAMEDATA_DIRECTORY: &'static str = "gamedata";

  /// The alias an entry name registered outside [`Self::GAMEDATA_DIRECTORY`] begins with.
  pub const FS_ROOT_ALIAS: &'static str = "$fs_root$";

  /// Whether a path names an archive volume by its extension alone, matching `.db*` and `.xdb*` without case.
  pub fn is_volume_path(path: impl AsRef<Path>) -> bool {
    get_path_extension(path.as_ref()).is_some_and(|extension| {
      let extension: String = extension.to_ascii_lowercase();

      extension.starts_with("db") || extension.starts_with("xdb")
    })
  }

  /// Whether this volume registers its entries at the gamedata directory itself, as every shipped volume does.
  pub fn is_mounted_at_gamedata(&self) -> bool {
    self
      .mount_prefix
      .strip_suffix('\\')
      .is_some_and(|directory| directory.eq_ignore_ascii_case(Self::GAMEDATA_DIRECTORY))
  }

  /// Where the engine registers one of this volume's entries, relative to `$fs_root$`: the mount prefix, then the name
  /// as authored, concatenated (`fs_entry_point + header.name`, `CLocatorAPI::ProcessArchive`).
  ///
  /// The prefix is spelled in lower case, as the engine folds every registered path: two volumes whose entry points
  /// differ only in case register their entries at one place, and their names have to say so.
  pub fn join_registered_path(&self, authored_name: &str) -> String {
    let mut registered: String = String::with_capacity(self.mount_prefix.len() + authored_name.len());

    registered.extend(self.mount_prefix.chars().flat_map(char::to_lowercase));
    registered.push_str(authored_name);

    registered
  }

  /// The name an archive project lists one of this volume's entries under, which is where the engine registers it: the
  /// path below [`Self::GAMEDATA_DIRECTORY`] where it registers there, as nearly every entry does, and otherwise its
  /// registered path behind [`Self::FS_ROOT_ALIAS`], which no path below gamedata can spell.
  ///
  /// Decided per entry and by no other volume, so a name never changes with the set its volume is read in, and a volume
  /// mounted at `$fs_root$\` itself can hold `gamedata\configs\system.ltx` beside `bin\xrcore.dll`.
  ///
  /// Borrowed where the name is the authored one or a tail of it, as for every entry of a volume mounted at gamedata
  /// itself. A project naming a whole volume decides how once ([`ArchiveEntryNaming`]) rather than per entry.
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

  use super::ArchiveDescriptor;

  #[test]
  fn recognizes_volume_extensions_without_case() {
    assert!(ArchiveDescriptor::is_volume_path("game.db0"));
    assert!(ArchiveDescriptor::is_volume_path("GAME.DB0"));
    assert!(ArchiveDescriptor::is_volume_path("mod.xdb1"));
    assert!(!ArchiveDescriptor::is_volume_path("readme.txt"));
    assert!(!ArchiveDescriptor::is_volume_path("noextension"));
  }

  fn mounted_at(mount_prefix: &str) -> ArchiveDescriptor {
    ArchiveDescriptor {
      created_at: None,
      modified_at: None,
      entries: 0,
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
  fn is_mounted_at_gamedata_only_at_the_directory_itself() {
    assert!(mounted_at("gamedata\\").is_mounted_at_gamedata());
    assert!(mounted_at("GameData\\").is_mounted_at_gamedata());

    for prefix in ["gamedata", "gamedata\\configs\\", "", "levels\\"] {
      assert!(!mounted_at(prefix).is_mounted_at_gamedata(), "'{prefix}'");
    }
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
