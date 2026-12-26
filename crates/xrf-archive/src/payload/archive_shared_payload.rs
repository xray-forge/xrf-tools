use std::sync::Arc;

use serde::Serialize;

use crate::volume::ArchiveFileDescriptor;

/// Fields that identify a payload, ordered by its place in the volume set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct PayloadLocation {
  volume: u32,
  offset: u64,
  size_compressed: u64,
  size_real: u64,
  crc: u32,
}

/// Name of a file row with its payload's location, ordered by location and then name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct LocatedName<'a> {
  location: PayloadLocation,
  name: &'a Arc<str>,
}

/// Payload shared by several file entries of one volume set.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveSharedPayload {
  /// Position of the volume in [`crate::ArchiveProject::list_archives`].
  pub volume: u32,
  /// Offset of the payload in its volume, in bytes.
  pub offset: u64,
  /// Stored size in bytes.
  pub size_compressed: u64,
  /// Unpacked size in bytes.
  pub size_real: u64,
  /// CRC32 of the unpacked payload.
  pub crc: u32,
  /// Project names of the file entries sharing the payload, sorted; always two or more.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Vec<String>))]
  pub names: Vec<Arc<str>>,
}

impl ArchiveSharedPayload {
  /// Finds the payloads shared by two or more file entries, in volume and offset order.
  pub fn derive<'a>(entries: impl IntoIterator<Item = &'a ArchiveFileDescriptor>) -> Vec<Self> {
    let mut rows: Vec<LocatedName<'a>> = entries
      .into_iter()
      .filter(|entry| !entry.is_directory)
      .map(|entry| LocatedName {
        location: Self::location_of(entry),
        name: &entry.name,
      })
      .collect();

    rows.sort_unstable();

    rows
      .chunk_by(|first, second| first.location == second.location)
      .filter(|run| run.len() > 1)
      .map(|run| {
        let location: PayloadLocation = run[0].location;

        Self {
          volume: location.volume,
          offset: location.offset,
          size_compressed: location.size_compressed,
          size_real: location.size_real,
          crc: location.crc,
          names: run.iter().map(|row| Arc::clone(row.name)).collect(),
        }
      })
      .collect()
  }

  /// Returns whether `entry` is a file with this payload.
  pub fn locates(&self, entry: &ArchiveFileDescriptor) -> bool {
    !entry.is_directory && Self::location_of(entry) == self.get_location()
  }

  /// Lists the names sharing this payload other than `name`, sorted.
  pub fn get_others_of(&self, name: &str) -> impl Iterator<Item = &Arc<str>> {
    self.names.iter().filter(move |it| it.as_ref() != name)
  }

  fn get_location(&self) -> PayloadLocation {
    PayloadLocation {
      volume: self.volume,
      offset: self.offset,
      size_compressed: self.size_compressed,
      size_real: self.size_real,
      crc: self.crc,
    }
  }

  fn location_of(entry: &ArchiveFileDescriptor) -> PayloadLocation {
    PayloadLocation {
      volume: entry.volume,
      offset: entry.offset,
      size_compressed: entry.size_compressed,
      size_real: entry.size_real,
      crc: entry.crc,
    }
  }
}

#[cfg(test)]
mod tests {
  use std::sync::Arc;

  use super::ArchiveSharedPayload;
  use crate::volume::ArchiveFileDescriptor;

  fn entry(
    name: &str,
    volume: u32,
    offset: u64,
    size_compressed: u64,
    size_real: u64,
    crc: u32,
  ) -> ArchiveFileDescriptor {
    ArchiveFileDescriptor::new(crc, Arc::from(name), offset, size_compressed, size_real).in_volume(volume)
  }

  #[test]
  fn groups_entries_a_reader_would_locate_at_the_same_bytes() {
    let entries: [ArchiveFileDescriptor; 4] = [
      entry("configs\\third.ltx", 0, 64, 20, 80, 7),
      entry("configs\\first.ltx", 0, 64, 20, 80, 7),
      entry("configs\\second.ltx", 0, 64, 20, 80, 7),
      entry("textures\\wall.dds", 0, 84, 40, 40, 9),
    ];

    let payloads: Vec<ArchiveSharedPayload> = ArchiveSharedPayload::derive(&entries);

    assert_eq!(payloads.len(), 1, "the texture has its own bytes");
    assert_eq!(
      payloads[0].names,
      vec![
        Arc::from("configs\\first.ltx"),
        Arc::from("configs\\second.ltx"),
        Arc::from("configs\\third.ltx")
      ],
      "names are sorted rather than left in map order"
    );
    assert_eq!(
      (payloads[0].offset, payloads[0].size_compressed, payloads[0].crc),
      (64, 20, 7)
    );
    assert!(payloads[0].locates(&entries[1]));
    assert!(!payloads[0].locates(&entries[3]));
    assert_eq!(
      payloads[0].get_others_of("configs\\second.ltx").collect::<Vec<_>>(),
      vec![&Arc::from("configs\\first.ltx"), &Arc::from("configs\\third.ltx")]
    );
  }

  #[test]
  fn an_equal_location_in_another_volume_is_another_payload() {
    // The same offset in two volumes is two payloads.
    let entries: [ArchiveFileDescriptor; 4] = [
      entry("a.dds", 0, 64, 40, 40, 9),
      entry("b.dds", 0, 64, 40, 40, 9),
      entry("c.dds", 1, 64, 40, 40, 9),
      entry("d.dds", 1, 64, 40, 40, 9),
    ];

    let payloads: Vec<ArchiveSharedPayload> = ArchiveSharedPayload::derive(&entries);

    assert_eq!(payloads.len(), 2);
    assert_eq!(
      (payloads[0].volume, payloads[1].volume),
      (0, 1),
      "ordered by volume, then offset"
    );
    assert_eq!(payloads[0].names, vec![Arc::from("a.dds"), Arc::from("b.dds")]);
    assert_eq!(payloads[1].names, vec![Arc::from("c.dds"), Arc::from("d.dds")]);
  }

  #[test]
  fn a_field_apart_is_not_shared() {
    // Every field has to match: an empty file shares its offset with the entry written after it, and two payloads can
    // have one size and checksum at different offsets.
    let entries: [ArchiveFileDescriptor; 4] = [
      entry("configs\\empty.ltx", 0, 64, 0, 0, 0),
      entry("configs\\system.ltx", 0, 64, 20, 80, 7),
      entry("textures\\a.dds", 0, 84, 40, 40, 9),
      entry("textures\\b.dds", 0, 124, 40, 40, 9),
    ];

    assert!(ArchiveSharedPayload::derive(&entries).is_empty());
  }

  #[test]
  fn directory_rows_share_nothing() {
    let entries: [ArchiveFileDescriptor; 3] = [
      entry("configs\\", 0, 0, 0, 0, 0),
      entry("textures\\", 0, 0, 0, 0, 0),
      entry("configs\\empty.ltx", 0, 0, 0, 0, 0),
    ];

    assert!(
      ArchiveSharedPayload::derive(&entries).is_empty(),
      "a payload-less row is not a payload two names share"
    );
  }

  #[test]
  fn empty_files_at_one_offset_are_one_payload() {
    // xrCompress and xrf-archive-pack alias a second empty file to the first, which gives two empty rows at one offset.
    let entries: [ArchiveFileDescriptor; 2] = [
      entry("configs\\a_empty.ltx", 0, 64, 0, 0, 0),
      entry("configs\\b_empty.ltx", 0, 64, 0, 0, 0),
    ];

    assert_eq!(ArchiveSharedPayload::derive(&entries).len(), 1);
  }
}
