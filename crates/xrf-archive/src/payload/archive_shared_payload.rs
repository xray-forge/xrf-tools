use std::sync::Arc;

use serde::Serialize;

use crate::volume::ArchiveFileDescriptor;

/// The fields a reader locates and checks a payload by, ordered by where the payload sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct PayloadLocation {
  volume: u32,
  offset: u32,
  size_compressed: u32,
  size_real: u32,
  crc: u32,
}

/// One file row's name at its payload's location, ordered by location and then name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct LocatedName<'a> {
  location: PayloadLocation,
  name: &'a Arc<str>,
}

/// Stored bytes that several file entries of one volume set locate at once.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveSharedPayload {
  /// Which volume holds the bytes, as a position in [`crate::ArchiveProject::list_archives`].
  pub volume: u32,
  /// Byte offset of the payload inside its volume.
  pub offset: u32,
  /// Payload bytes as stored in the volume.
  pub size_compressed: u32,
  /// Payload bytes once unpacked.
  pub size_real: u32,
  /// CRC32 of the unpacked payload.
  pub crc: u32,
  /// Authored names of every file entry located here, in name order; always two or more.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Vec<String>))]
  pub names: Vec<Arc<str>>,
}

impl ArchiveSharedPayload {
  /// The payloads more than one file entry locates, in volume and offset order.
  ///
  /// Every file row is sorted once by its location and name, so each payload is a run of equal locations whose names
  /// already stand in order, and a payload one entry alone locates costs no allocation.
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

  /// Whether `entry` is one of the rows located here.
  pub fn locates(&self, entry: &ArchiveFileDescriptor) -> bool {
    !entry.is_directory && Self::location_of(entry) == self.get_location()
  }

  /// The names located here other than `name`, in name order.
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
    offset: u32,
    size_compressed: u32,
    size_real: u32,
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
    // An offset addresses one volume, so the same numbers in two volumes are two payloads that happen to agree.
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
    // Every field a reader checks has to agree: an empty file and the entry written right after it share an offset
    // and nothing else, and two payloads of one size and checksum at different offsets are two payloads.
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
    // xrCompress and xrf-archive-pack both alias a second empty file onto the first, so the reader sees two
    // zero-length rows at one offset, which is a shared payload of nothing.
    let entries: [ArchiveFileDescriptor; 2] = [
      entry("configs\\a_empty.ltx", 0, 64, 0, 0, 0),
      entry("configs\\b_empty.ltx", 0, 64, 0, 0, 0),
    ];

    assert_eq!(ArchiveSharedPayload::derive(&entries).len(), 1);
  }
}
