use std::borrow::Cow;
use std::sync::Arc;

use serde::Serialize;
use xrf_hash::Crc32;

use crate::volume::{ArchiveEntryCoding, ArchiveEntryNaming, ArchivePrecedence};

/// One entry of a volume's name table: where its payload sits and how to verify it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveFileDescriptor {
  /// Entry name as authored, which the engine registers under its volume's entry point.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub authored_name: Arc<str>,
  /// How the payload is stored.
  pub coding: ArchiveEntryCoding,
  /// CRC32 of the unpacked payload, recorded by the packer.
  pub crc: u32,
  /// Where an LZ4 payload's run of blocks starts in its volume's [`crate::ArchiveBlockTable`].
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub first_block: u32,
  /// Whether the entry names a directory rather than a file with bytes.
  pub is_directory: bool,
  /// Entry name within its project ([`crate::ArchiveDescriptor::join_entry_name`]): its path below gamedata, or behind
  /// `$fs_root$\` when outside it.
  #[cfg_attr(feature = "typescript-bindings", specta(type = String))]
  pub name: Arc<str>,
  /// Byte offset of the payload inside its volume.
  pub offset: u64,
  /// Payload bytes as stored in the volume.
  pub size_compressed: u64,
  /// Payload bytes once unpacked.
  pub size_real: u64,
  /// Position of the entry's row in its volume's name table, which orders two copies of one engine path inside one
  /// volume as the engine registers them: the later row overwrites the earlier.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub row: u32,
  /// Which volume holds the payload, as a position in [`crate::ArchiveProject::list_archives`].
  pub volume: u32,
}

impl ArchiveFileDescriptor {
  /// Creates a descriptor from the fields a `.db` name table records, its coding told by the
  /// sizes, which differ where it is compressed.
  pub fn new(crc: u32, name: Arc<str>, offset: u64, size_compressed: u64, size_real: u64) -> Self {
    Self {
      authored_name: Arc::clone(&name),
      coding: ArchiveEntryCoding::of_db_sizes(size_compressed, size_real),
      crc,
      first_block: 0,
      is_directory: Self::is_directory_name(&name),
      name,
      offset,
      size_compressed,
      size_real,
      row: 0,
      volume: 0,
    }
  }

  /// The same entry, stored as an `.xrfdb` row says: in `coding`, an LZ4 one in blocks from `first_block` on.
  pub(crate) fn coded_as(mut self, coding: ArchiveEntryCoding, first_block: u32) -> Self {
    self.coding = coding;
    self.first_block = first_block;
    self
  }

  /// The same entry, read from row `row` of its volume's name table.
  pub fn at_row(mut self, row: u32) -> Self {
    self.row = row;
    self
  }

  /// The same entry, attributed to the volume at `volume` of its project.
  pub fn in_volume(mut self, volume: u32) -> Self {
    self.volume = volume;

    self
  }

  /// Returns the entry renamed by its volume's `naming`.
  pub(crate) fn named_by(mut self, naming: &ArchiveEntryNaming) -> Self {
    // Shared with the authored name where the volume mounts at gamedata itself, which is nearly every entry.
    match naming.name(&self.authored_name) {
      Cow::Owned(name) => self.name = name.into(),
      Cow::Borrowed(name) if name.len() != self.authored_name.len() => self.name = name.into(),
      Cow::Borrowed(_) => {}
    }

    self
  }

  /// What decides between this copy of an engine path and another, the greater winning.
  pub fn get_precedence(&self) -> ArchivePrecedence {
    ArchivePrecedence {
      volume: self.volume,
      row: self.row,
    }
  }

  /// Whether the payload is stored in any other form than the file itself.
  pub fn is_compressed(&self) -> bool {
    self.coding != ArchiveEntryCoding::Raw
  }

  /// Whether a name is a directory's, which a separator closes.
  pub(crate) fn is_directory_name(name: &str) -> bool {
    name.ends_with(['\\', '/'])
  }

  /// The checksum a descriptor records for an unpacked payload, [`Self::crc`]: CRC32, as xrCompress writes it,
  /// in either volume format.
  pub fn crc_of(contents: &[u8]) -> u32 {
    Crc32::of(contents)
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
    // The CRC-32 check value, as every implementation of the IEEE polynomial gives it.
    assert_eq!(ArchiveFileDescriptor::crc_of(b"123456789"), 0xCBF4_3926);
  }

  #[test]
  fn an_entry_belongs_to_the_volume_it_is_attributed_to() {
    let descriptor: ArchiveFileDescriptor = ArchiveFileDescriptor::new(0, "configs\\system.ltx".into(), 0, 0, 0);

    // A name table cannot say which volume it is, so a descriptor starts at the first and is placed by its project.
    assert_eq!(descriptor.volume, 0);
    assert_eq!(descriptor.in_volume(3).volume, 3);
  }

  /// Returns the naming of a volume with `mount_prefix`.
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
