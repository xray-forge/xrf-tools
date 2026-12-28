use std::borrow::Cow;
use std::sync::Arc;

use serde::Serialize;
use xray_archive::DbVolumeEntry;
use xrf_hash::Crc32;

use crate::volume::{ArchiveEntryCoding, ArchiveEntryNaming, ArchivePrecedence};

/// Entry of a volume's name table, a file or a directory.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveFileDescriptor {
  /// Name as the volume records it, relative to its mount prefix.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub authored_name: Arc<str>,
  /// Storage of the payload.
  pub coding: ArchiveEntryCoding,
  /// CRC32 of the unpacked payload.
  pub crc: u32,
  /// Position of an LZ4 entry's first block in its volume's [`crate::ArchiveBlockTable`].
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub first_block: u32,
  /// Whether the entry names a directory rather than a file.
  pub is_directory: bool,
  /// Name in the project ([`crate::ArchiveDescriptor::join_entry_name`]): the path below gamedata, or the registered
  /// path behind `$fs_root$\` outside it.
  #[cfg_attr(feature = "typescript-bindings", specta(type = String))]
  pub name: Arc<str>,
  /// Offset of the payload in its volume, in bytes.
  pub offset: u64,
  /// Stored size in bytes.
  pub size_compressed: u64,
  /// Unpacked size in bytes.
  pub size_real: u64,
  /// Position of the row in its volume's name table; of two rows with one name, the later wins.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub row: u32,
  /// Position of the volume in [`crate::ArchiveProject::list_archives`].
  pub volume: u32,
}

impl ArchiveFileDescriptor {
  /// Creates a descriptor from the fields of a `.db` row, whose sizes tell its coding
  /// ([`DbVolumeEntry::is_compressed`]).
  pub fn new(crc: u32, name: Arc<str>, offset: u64, size_compressed: u64, size_real: u64) -> Self {
    Self::from(DbVolumeEntry {
      name,
      offset,
      size_compressed,
      size_real,
      crc,
    })
  }

  /// Returns the entry with the coding and first block of an `.xrfdb` row.
  pub(crate) fn coded_as(mut self, coding: ArchiveEntryCoding, first_block: u32) -> Self {
    self.coding = coding;
    self.first_block = first_block;
    self
  }

  /// Returns the entry placed at `row` of its volume's name table.
  pub fn at_row(mut self, row: u32) -> Self {
    self.row = row;
    self
  }

  /// Returns the entry placed in the volume at position `volume` of its project.
  pub fn in_volume(mut self, volume: u32) -> Self {
    self.volume = volume;

    self
  }

  /// Returns the entry renamed by its volume's `naming`.
  pub(crate) fn named_by(mut self, naming: &ArchiveEntryNaming) -> Self {
    // Shares the authored name's allocation when the volume mounts at gamedata, as nearly every entry does.
    match naming.name(&self.authored_name) {
      Cow::Owned(name) => self.name = name.into(),
      Cow::Borrowed(name) if name.len() != self.authored_name.len() => self.name = name.into(),
      Cow::Borrowed(_) => {}
    }

    self
  }

  /// Returns the precedence among copies of one path, where the greater wins.
  pub fn get_precedence(&self) -> ArchivePrecedence {
    ArchivePrecedence {
      volume: self.volume,
      row: self.row,
    }
  }

  /// Returns whether the payload is stored in any coding other than raw.
  pub fn is_compressed(&self) -> bool {
    self.coding != ArchiveEntryCoding::Raw
  }

  /// Returns whether a name ends in a separator, which marks a directory.
  pub(crate) fn is_directory_name(name: &str) -> bool {
    name.ends_with(['\\', '/'])
  }

  /// Returns the CRC32 of unpacked contents, as [`Self::crc`] records it in both formats.
  pub fn crc_of(contents: &[u8]) -> u32 {
    Crc32::of(contents)
  }
}

impl From<DbVolumeEntry> for ArchiveFileDescriptor {
  fn from(entry: DbVolumeEntry) -> Self {
    Self {
      authored_name: Arc::clone(&entry.name),
      coding: if entry.is_compressed() {
        ArchiveEntryCoding::Lzo
      } else {
        ArchiveEntryCoding::Raw
      },
      crc: entry.crc,
      first_block: 0,
      is_directory: Self::is_directory_name(&entry.name),
      name: entry.name,
      offset: entry.offset,
      size_compressed: entry.size_compressed,
      size_real: entry.size_real,
      row: 0,
      volume: 0,
    }
  }
}

impl From<&ArchiveFileDescriptor> for DbVolumeEntry {
  /// Returns the row an entry of a `.db` volume was read from.
  fn from(descriptor: &ArchiveFileDescriptor) -> Self {
    Self {
      name: Arc::clone(&descriptor.authored_name),
      offset: descriptor.offset,
      size_compressed: descriptor.size_compressed,
      size_real: descriptor.size_real,
      crc: descriptor.crc,
    }
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;
  use std::sync::Arc;

  use super::ArchiveFileDescriptor;
  use crate::volume::{ArchiveDescriptor, ArchiveEntryNaming, ArchiveVolumeFormat};

  #[test]
  fn records_the_payload_crc32_as_xr_compress_does() {
    // The standard check value of the IEEE CRC-32.
    assert_eq!(ArchiveFileDescriptor::crc_of(b"123456789"), 0xCBF4_3926);
  }

  #[test]
  fn an_entry_belongs_to_the_volume_it_is_attributed_to() {
    let descriptor: ArchiveFileDescriptor = ArchiveFileDescriptor::new(0, "configs\\system.ltx".into(), 0, 0, 0);

    // A name table does not know its volume, so the project sets it later.
    assert_eq!(descriptor.volume, 0);
    assert_eq!(descriptor.in_volume(3).volume, 3);
  }

  fn naming(mount_prefix: &str) -> ArchiveEntryNaming {
    ArchiveEntryNaming::of(&ArchiveDescriptor {
      created_at: None,
      modified_at: None,
      entries: 0,
      format: ArchiveVolumeFormat::Db,
      output_root_path: PathBuf::new(),
      mount_prefix: String::from(mount_prefix),
      path: PathBuf::from("a.db0"),
      size_compressed: 0,
      size_real: 0,
    })
  }

  #[test]
  fn an_entry_named_by_its_volume_keeps_its_authored_name() {
    let descriptor: ArchiveFileDescriptor =
      ArchiveFileDescriptor::new(0, "common.ltx".into(), 0, 0, 0).named_by(&naming("gamedata\\configs\\"));

    assert_eq!(&*descriptor.name, "configs\\common.ltx");
    assert_eq!(&*descriptor.authored_name, "common.ltx");

    let authored: ArchiveFileDescriptor =
      ArchiveFileDescriptor::new(0, "common.ltx".into(), 0, 0, 0).named_by(&naming("gamedata\\"));

    assert!(
      Arc::ptr_eq(&authored.name, &authored.authored_name),
      "a gamedata volume's name shares the authored one rather than copying it"
    );
  }

  #[test]
  fn an_entry_with_a_trailing_separator_is_marked_a_directory() {
    for name in ["meshes\\", "meshes\\actors\\", "meshes/actors/"] {
      assert!(
        ArchiveFileDescriptor::new(0, name.into(), 0, 0, 0).is_directory,
        "'{name}' names a directory"
      );
    }

    assert!(!ArchiveFileDescriptor::new(0, "meshes\\empty.ltx".into(), 0, 0, 0).is_directory);
    assert!(!ArchiveFileDescriptor::new(0, "meshes\\actors\\stalker.ogf".into(), 0, 512, 512).is_directory);
  }

  #[test]
  fn a_db_entry_is_compressed_when_its_sizes_differ() {
    assert!(ArchiveFileDescriptor::new(0, "configs\\system.ltx".into(), 0, 20, 80).is_compressed());
    assert!(!ArchiveFileDescriptor::new(0, "textures\\wall.dds".into(), 0, 40, 40).is_compressed());
    assert!(!ArchiveFileDescriptor::new(0, "configs\\empty.ltx".into(), 0, 0, 0).is_compressed());
  }
}
