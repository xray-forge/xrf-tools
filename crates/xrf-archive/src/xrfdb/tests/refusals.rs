use std::path::{Path, PathBuf};

use super::fixtures::{
  BLOCK, create_noise, create_root, create_text, describe_refusal, find, forge_volume, locate_raw,
};
use crate::archive_project::ArchiveProject;
use crate::payload::ArchiveOpenVolumes;
use crate::volume::{ArchiveEntryCoding, ArchiveFileDescriptor};
use crate::xrfdb::xrfdb_header::XrfdbHeader;
use crate::xrfdb::{XrfdbEncoder, XrfdbPayload, XrfdbPayloadLocation, XrfdbVolumeWriter};

/// A change to a whole volume's header and what its refusal says.
struct HeaderCase {
  edit: fn(&mut XrfdbHeader),
  expected: &'static str,
}

/// Checks that a forged volume of one row is refused with words of `expected`.
fn assert_row_refused(root: &Path, blocks: &[usize], location: XrfdbPayloadLocation, expected: &str) {
  let path: PathBuf = root.join("forged.xrfdb");

  forge_volume(&path, &[7; 100], blocks, &[("a.bin", location)], |_| {});

  let error: String = describe_refusal(&path);

  assert!(error.contains(expected), "expected '{expected}', got: {error}");
}

#[test]
fn a_header_that_disagrees_with_the_file_is_refused() {
  let path: PathBuf = create_root("headers").join("forged.xrfdb");
  let cases: [HeaderCase; 9] = [
    HeaderCase {
      edit: |header| header.version = 2,
      expected: "is of version 2",
    },
    HeaderCase {
      edit: |header| header.block_size = 0,
      expected: "blocks of 0 bytes",
    },
    HeaderCase {
      edit: |header| header.block_size = u32::MAX,
      expected: "blocks of 4294967295 bytes",
    },
    HeaderCase {
      edit: |header| header.table_offset = u64::MAX,
      expected: "does not end its",
    },
    HeaderCase {
      edit: |header| header.table_offset -= 1,
      expected: "does not end its",
    },
    HeaderCase {
      edit: |header| header.table_size_compressed = u64::MAX,
      expected: "does not end its",
    },
    HeaderCase {
      edit: |header| header.table_size_real = u64::MAX,
      expected: "declares a file list",
    },
    HeaderCase {
      edit: |header| header.mount_prefix_size = u32::MAX,
      expected: "does not end its",
    },
    HeaderCase {
      edit: |header| header.table_crc ^= 1,
      expected: "fails its checksum",
    },
  ];

  forge_volume(&path, &[7; 100], &[], &[("a.bin", locate_raw(100))], |_| {});
  assert!(ArchiveProject::new(&path).is_ok(), "as forged, the volume opens");

  for HeaderCase { edit, expected } in cases {
    forge_volume(&path, &[7; 100], &[], &[("a.bin", locate_raw(100))], edit);

    let error: String = describe_refusal(&path);

    assert!(error.contains(expected), "expected '{expected}', got: {error}");
  }
}

#[test]
fn a_row_that_disagrees_with_the_volume_is_refused() {
  let root: PathBuf = create_root("rows");
  let raw: XrfdbPayloadLocation = locate_raw(100);
  let lz4: XrfdbPayloadLocation = XrfdbPayloadLocation {
    code: XrfdbPayloadLocation::CODE_LZ4,
    size_real: BLOCK as u64 + 10,
    ..raw
  };

  for (location, expected) in [
    (XrfdbPayloadLocation { offset: 0, ..raw }, "outside its payloads"),
    (
      XrfdbPayloadLocation {
        offset: u64::MAX,
        ..raw
      },
      "outside its payloads",
    ),
    (
      XrfdbPayloadLocation {
        size_compressed: 101,
        ..raw
      },
      "outside its payloads",
    ),
    (
      XrfdbPayloadLocation { size_real: 99, ..raw },
      "stores entry 'a.bin' raw",
    ),
    (
      XrfdbPayloadLocation {
        code: 9,
        size_real: u64::MAX,
        ..raw
      },
      "bytes together",
    ),
  ] {
    assert_row_refused(&root, &[], location, expected);
  }

  // Two blocks, 256 KiB and 10 bytes of them, in the 100 bytes the row takes.
  let many: XrfdbPayloadLocation = XrfdbPayloadLocation {
    size_real: u64::MAX,
    ..lz4
  };
  let later: XrfdbPayloadLocation = XrfdbPayloadLocation {
    first_block: u32::MAX,
    ..lz4
  };

  assert_row_refused(&root, &[90], lz4, "takes blocks from 0 on");
  assert_row_refused(&root, &[90, 10], many, "takes blocks from 0 on");
  assert_row_refused(&root, &[90, 10], later, "takes blocks from 4294967295 on");
  assert_row_refused(&root, &[90, 10], lz4, "stores a block of 262144 bytes in 90");
  assert_row_refused(&root, &[2000, 11], lz4, "stores a block of 10 bytes in 11");
  assert_row_refused(&root, &[2000, 10], lz4, "its blocks take 2010");
}

#[test]
fn a_file_list_cut_inside_a_row_is_refused() {
  let root: PathBuf = create_root("cut_list");
  let path: PathBuf = root.join("forged.xrfdb");

  // A block count no list of this size could hold: the payload is taken for the list.
  forge_volume(&path, &[0xFF; 100], &[], &[], |header| {
    header.table_offset -= 100;
    header.table_size_compressed += 100;
    header.table_size_real += 100;
    header.table_crc = ArchiveFileDescriptor::crc_of(&[[0xFF; 100].as_slice(), &[0; 4]].concat());
  });

  let error: String = describe_refusal(&path);

  assert!(error.contains("archive blocks"), "got: {error}");
}

#[test]
fn an_unknown_coding_is_refused_only_once_its_entry_is_read() {
  let path: PathBuf = create_root("unknown_coding").join("later.xrfdb");
  let later: XrfdbPayloadLocation = XrfdbPayloadLocation {
    code: 9,
    size_real: 1 << 50,
    ..locate_raw(100)
  };

  forge_volume(
    &path,
    &[7; 100],
    &[],
    &[("later.dds", later), ("known.ogg", locate_raw(100))],
    |_| {},
  );

  let project: ArchiveProject = ArchiveProject::new(&path).expect("the volume opens");
  let error: String = project
    .read_file_bytes("later.dds")
    .expect_err("the coding is unknown")
    .to_string();

  assert_eq!(find(&project, "later.dds").coding, ArchiveEntryCoding::Unknown(9));
  assert!(
    error.contains("later.dds") && error.contains("coding 9"),
    "got: {error}"
  );
  assert_eq!(project.read_file_bytes("known.ogg").expect("the other reads"), [7; 100]);
}

#[test]
fn a_wrong_checksum_is_found_only_by_a_verified_read() {
  let path: PathBuf = create_root("checksum").join("damaged.xrfdb");

  forge_volume(&path, &[7; 100], &[], &[("a.ogg", locate_raw(100))], |_| {});

  let project: ArchiveProject = ArchiveProject::new(&path).expect("the volume opens");
  let volumes: ArchiveOpenVolumes<'_> = project.open_volumes().expect("the volume opens for reads");

  assert!(volumes.read_bytes(find(&project, "a.ogg")).is_ok());
  assert!(
    volumes
      .read_verified(find(&project, "a.ogg"))
      .expect_err("the checksum disagrees")
      .to_string()
      .contains("CRC")
  );
}

#[test]
fn a_volume_of_the_other_format_than_its_name_says_is_refused() {
  let root: PathBuf = create_root("misnamed");

  XrfdbVolumeWriter::create(root.join("a.xrfdb"), "")
    .expect("volume created")
    .finish()
    .expect("volume finished");
  xrf_fs::copy(root.join("a.xrfdb"), root.join("a.db0")).expect("the volume is renamed");
  xrf_fs::write(root.join("b.xrfdb"), [1, 0, 0, 0, 0, 0, 0, 0]).expect("a .db volume is written");

  assert!(describe_refusal(&root.join("a.db0")).contains("holds an xrfdb volume"));
  assert!(describe_refusal(&root.join("b.xrfdb")).contains("does not start as one"));
}

#[test]
fn a_set_of_both_formats_is_refused() {
  let root: PathBuf = create_root("mixed");

  // Neither is even a volume: the set is refused before either is read.
  xrf_fs::write(root.join("a.db0"), b"").expect("a file is written");
  xrf_fs::write(root.join("b.xrfdb0"), b"").expect("a file is written");

  let error: String = describe_refusal(&root);

  assert!(error.contains("a.db0") && error.contains("b.xrfdb0"), "got: {error}");
}

#[test]
fn volumes_of_one_set_merge_as_db_ones_do() {
  let root: PathBuf = create_root("merged");
  let mut encoder: XrfdbEncoder = XrfdbEncoder::new();

  // The second volume's entries take blocks of their own table, not the first's.
  for (volume, size) in [("base.xrfdb0", 3 * BLOCK), ("base.xrfdb1", 2000)] {
    let mut writer: XrfdbVolumeWriter = XrfdbVolumeWriter::create(root.join(volume), "gamedata\\").expect("created");

    writer
      .write_entry("noise.ogg", &XrfdbPayload::new_raw(create_noise(50)))
      .expect("entry written");
    writer
      .write_entry("a.ltx", &encoder.encode(create_text(size)))
      .expect("entry written");
    writer.finish().expect("volume finished");
  }

  let project: ArchiveProject = ArchiveProject::new(&root).expect("the set opens");
  let volumes: ArchiveOpenVolumes<'_> = project.open_volumes().expect("the set opens for reads");

  assert!(project.read_file_bytes("a.ltx").expect("the later copy reads") == create_text(2000));
  assert_eq!(project.list_shadowed().len(), 2);

  for entry in project.list_shadowed() {
    assert!(volumes.read_verified(entry).is_ok(), "{}", entry.name);
  }
}
