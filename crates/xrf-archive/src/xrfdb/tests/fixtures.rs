use std::path::{Path, PathBuf};

use xrf_testing::GeneratedResources;

use crate::archive_project::ArchiveProject;
use crate::volume::ArchiveFileDescriptor;
use crate::xrfdb::payload::{XrfdbEncoder, XrfdbPayloadLocation};
use crate::xrfdb::table::XrfdbTableBuilder;
use crate::xrfdb::xrfdb_header::XrfdbHeader;

pub(super) const BLOCK: usize = XrfdbEncoder::BLOCK_SIZE;

/// Mount prefix of a forged volume, so entry names equal their authored ones.
const MOUNT_PREFIX: &str = "gamedata\\";

/// Creates an empty directory for one test.
pub(super) fn create_root(name: &str) -> PathBuf {
  GeneratedResources::create_dir(&format!("xrfdb/{name}")).expect("scratch root")
}

/// Returns bytes LZ4 cannot compress.
pub(super) fn create_noise(size: usize) -> Vec<u8> {
  let mut state: u32 = 0x9E37_79B9;

  (0..size)
    .map(|_| {
      state ^= state << 13;
      state ^= state >> 17;
      state ^= state << 5;
      (state >> 24) as u8
    })
    .collect()
}

/// Returns compressible text in which no two blocks are equal.
pub(super) fn create_text(size: usize) -> Vec<u8> {
  (0..)
    .flat_map(|line: u32| format!("section_{line} = value\r\n").into_bytes())
    .take(size)
    .collect()
}

pub(super) fn find<'a>(project: &'a ArchiveProject, name: &str) -> &'a ArchiveFileDescriptor {
  project.find_file(name).expect("the entry is listed")
}

/// Returns the error of opening the volume at `path`.
pub(super) fn describe_refusal(path: &Path) -> String {
  ArchiveProject::new(path)
    .expect_err("the volume is refused")
    .to_string()
}

/// Writes a volume the writer would not produce: a header changed by `edit`, `payloads`, and a raw file list of `rows`
/// over `blocks`.
pub(super) fn forge_volume(
  path: &Path,
  payloads: &[u8],
  blocks: &[usize],
  rows: &[(&str, XrfdbPayloadLocation)],
  edit: impl FnOnce(&mut XrfdbHeader),
) {
  let mut table: XrfdbTableBuilder = XrfdbTableBuilder::default();

  table.push_blocks(blocks).expect("blocks fit");

  for (name, location) in rows {
    table.push_row(name, location).expect("a row fits");
  }

  let table: Vec<u8> = table.into_bytes().expect("a list fits");
  let mut header: XrfdbHeader = XrfdbHeader::new(BLOCK as u32, MOUNT_PREFIX.len() as u32);

  header.table_offset = (XrfdbHeader::SIZE + MOUNT_PREFIX.len() + payloads.len()) as u64;
  header.table_size_compressed = table.len() as u64;
  header.table_size_real = table.len() as u64;
  header.table_crc = ArchiveFileDescriptor::crc_of(&table);
  edit(&mut header);

  xrf_fs::write(
    path,
    [&header.to_bytes()[..], MOUNT_PREFIX.as_bytes(), payloads, &table].concat(),
  )
  .expect("volume written");
}

/// Returns the location of a raw payload of `size` bytes at the start of a forged volume.
pub(super) fn locate_raw(size: u64) -> XrfdbPayloadLocation {
  XrfdbPayloadLocation {
    code: XrfdbPayloadLocation::CODE_RAW,
    crc: 0,
    offset: (XrfdbHeader::SIZE + MOUNT_PREFIX.len()) as u64,
    size_compressed: size,
    size_real: size,
    first_block: 0,
  }
}
