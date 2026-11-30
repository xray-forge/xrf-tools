use std::borrow::Cow;
use std::sync::Arc;

use serde::Serialize;

use crate::volume::ArchiveEntryNaming;

/// One entry of a volume's name table: where its payload sits and how to verify it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveFileDescriptor {
  /// Entry name as authored, which the engine registers under its volume's entry point.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub authored_name: Arc<str>,
  /// CRC32 of the unpacked payload, recorded by the packer and verified on decompression.
  pub crc: u32,
  /// Whether the entry names a directory rather than a file with bytes.
  pub is_directory: bool,
  /// Entry name within its project, which is where the engine registers it
  /// ([`crate::ArchiveDescriptor::join_entry_name`]): its path below gamedata, as nearly every entry's is, or its path
  /// behind `$fs_root$\` elsewhere. A volume mounted at gamedata itself names each entry as authored.
  #[cfg_attr(feature = "typescript-bindings", specta(type = String))]
  pub name: Arc<str>,
  /// Byte offset of the payload inside its volume.
  pub offset: u32,
  /// Payload bytes as stored in the volume.
  pub size_compressed: u32,
  /// Payload bytes once unpacked.
  pub size_real: u32,
  /// Which volume holds the payload, as a position in [`crate::ArchiveProject::archives`].
  pub volume: u32,
}

impl ArchiveFileDescriptor {
  /// Creates a descriptor from the fields a name table records.
  pub fn new(crc: u32, name: Arc<str>, offset: u32, size_compressed: u32, size_real: u32) -> Self {
    Self {
      authored_name: Arc::clone(&name),
      crc,
      is_directory: name.ends_with(['\\', '/']),
      name,
      offset,
      size_compressed,
      size_real,
      volume: 0,
    }
  }

  /// The same entry, attributed to the volume at `volume` of its project.
  pub fn in_volume(mut self, volume: u32) -> Self {
    self.volume = volume;

    self
  }

  /// The same entry, named as the volume holding it names its entries.
  pub(crate) fn named_by(mut self, naming: &ArchiveEntryNaming) -> Self {
    // Shared with the authored name where the volume mounts at gamedata itself, which is nearly every entry.
    match naming.name(&self.authored_name) {
      Cow::Owned(name) => self.name = name.into(),
      Cow::Borrowed(name) if name.len() != self.authored_name.len() => self.name = name.into(),
      Cow::Borrowed(_) => {}
    }

    self
  }

  /// What decides between two copies of one engine path, the greater winning: the later volume, then the later
  /// authored name, which settles two spellings one volume holds the same way every time.
  pub fn get_precedence(&self) -> (u32, &str) {
    (self.volume, &self.name)
  }

  /// Whether the payload is stored LZO-compressed. Equal sizes are how the format says "stored as is".
  pub fn is_compressed(&self) -> bool {
    self.size_compressed != self.size_real
  }

  /// The checksum a descriptor records for an unpacked payload, [`Self::crc`]: CRC32, as xrCompress writes it.
  pub fn crc_of(contents: &[u8]) -> u32 {
    crc32fast::hash(contents)
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;
  use std::sync::Arc;

  use super::ArchiveFileDescriptor;
  use crate::volume::{ArchiveDescriptor, ArchiveEntryNaming};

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

  /// How a volume putting `mount_prefix` before its entries names them.
  fn naming(mount_prefix: &str) -> ArchiveEntryNaming {
    ArchiveEntryNaming::of(&ArchiveDescriptor {
      created_at: None,
      modified_at: None,
      entries: 0,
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
  fn an_entry_is_compressed_when_its_sizes_differ() {
    assert!(ArchiveFileDescriptor::new(0, "configs\\system.ltx".into(), 0, 20, 80).is_compressed());
    assert!(!ArchiveFileDescriptor::new(0, "textures\\wall.dds".into(), 0, 40, 40).is_compressed());
    assert!(!ArchiveFileDescriptor::new(0, "configs\\empty.ltx".into(), 0, 0, 0).is_compressed());
  }
}
