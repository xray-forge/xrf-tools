use std::path::PathBuf;

use xrf_fs::File;
use xrf_hash::Crc32;
use xrf_testing::GeneratedResources;

use crate::db_volume::DbVolume;
use crate::writer::{ArchiveCompressor, DbPayload, DbPayloadLocation, DbVolumeWriter};

const HEADER: &str = "[header]\r\nauto_load = true\r\nentry_point = gamedata\r\n";

fn create_path(name: &str) -> PathBuf {
  GeneratedResources::create_dir(&format!("db_writer/{name}"))
    .expect("scratch root")
    .join(format!("{name}.db"))
}

fn payload_of<'p>(stored: &'p [u8], contents: &[u8]) -> DbPayload<'p> {
  DbPayload {
    stored,
    size_real: contents.len() as u32,
    crc: Crc32::of(contents),
  }
}

#[test]
fn a_written_volume_reads_back_through_the_reader() {
  let path: PathBuf = create_path("round_trip");
  let text: Vec<u8> = "section = value\r\n".repeat(64).into_bytes();
  let coded: Vec<u8> = ArchiveCompressor::new().compress(&text);
  let mut writer: DbVolumeWriter = DbVolumeWriter::create(&path, Some(HEADER)).expect("volume created");

  writer.write_directory("configs\\").expect("directory written");

  let location: DbPayloadLocation = writer
    .write_entry("configs\\system.ltx", &payload_of(&coded, &text))
    .expect("entry written");

  writer
    .write_alias("configs\\copy.ltx", &location)
    .expect("alias written");
  writer
    .write_entry("textures\\a.dds", &payload_of(b"texels", b"texels"))
    .expect("entry written");

  let size: u64 = writer.finish().expect("volume finished");

  assert_eq!(xrf_fs::metadata(&path).expect("the volume is there").len(), size);

  let volume: DbVolume = DbVolume::read_from_path(&path).expect("the volume reads");
  let file: File = File::open(&path).expect("the volume opens");
  let read: Vec<(&str, bool, Vec<u8>)> = volume
    .entries
    .iter()
    .map(|entry| {
      (
        &*entry.name,
        entry.is_compressed(),
        entry.read_bytes(&file).expect("entry reads"),
      )
    })
    .collect();

  assert_eq!(volume.entry_point.as_deref(), Some("gamedata"));
  assert_eq!(
    read,
    [
      ("configs\\", false, Vec::new()),
      ("configs\\system.ltx", true, text.clone()),
      ("configs\\copy.ltx", true, text),
      ("textures\\a.dds", false, b"texels".to_vec()),
    ]
  );
}

#[test]
fn a_payload_unlike_its_row_is_refused() {
  let path: PathBuf = create_path("damaged");
  let text: Vec<u8> = b"section = value\r\n".repeat(64);
  let coded: Vec<u8> = ArchiveCompressor::new().compress(&text);
  let mut writer: DbVolumeWriter = DbVolumeWriter::create(&path, Some(HEADER)).expect("volume created");
  let whole: DbPayload<'_> = payload_of(&coded, &text);

  for (name, payload) in [
    (
      "crc.ltx",
      DbPayload {
        crc: whole.crc ^ 1,
        ..whole
      },
    ),
    (
      "size.ltx",
      DbPayload {
        size_real: whole.size_real + 1,
        ..whole
      },
    ),
  ] {
    writer.write_entry(name, &payload).expect("entry written");
  }

  writer.finish().expect("volume finished");

  let file: File = File::open(&path).expect("the volume opens");

  for entry in DbVolume::read_from_path(&path).expect("the volume reads").entries {
    assert!(entry.read_bytes(&file).is_err(), "{}", entry.name);
  }
}

#[test]
fn a_closed_size_holds_whatever_is_written() {
  let path: PathBuf = create_path("closed_size");
  let contents: Vec<u8> = (0..4000).map(|index: u32| (index * 7 % 251) as u8).collect();
  let payload: DbPayload<'_> = payload_of(&contents, &contents);
  let mut writer: DbVolumeWriter = DbVolumeWriter::create(&path, Some(HEADER)).expect("volume created");
  let limit: u64 = writer
    .get_closed_size_with("a.dds", Some(&payload))
    .expect("name encodes");

  assert_eq!(
    DbVolumeWriter::measure_rows(Some(HEADER), ["a.dds"]).expect("name encodes") + contents.len() as u64,
    limit,
    "an empty volume measures as its rows do"
  );

  writer.write_entry("a.dds", &payload).expect("entry written");

  let size: u64 = writer.finish().expect("volume finished");

  assert!(size <= limit, "{size} of {limit}");
}

#[test]
fn a_headless_volume_keeps_its_table_plain() {
  let path: PathBuf = create_path("headless");
  let mut writer: DbVolumeWriter = DbVolumeWriter::create(&path, None).expect("volume created");

  for index in 0..64 {
    writer
      .write_entry(&format!("configs\\entry_{index:02}.ltx"), &payload_of(b"a", b"a"))
      .expect("entry written");
  }

  let size: u64 = writer.finish().expect("volume finished");
  let bytes: Vec<u8> = xrf_fs::read(&path).expect("the volume reads");

  // The data chunk comes first, then the uncompressed table chunk with id 1 after its 64 one-byte payloads.
  assert_eq!(bytes[..8], [0, 0, 0, 0, 64, 0, 0, 0]);
  assert_eq!(bytes[72..76], [1, 0, 0, 0]);
  assert_eq!(bytes.len() as u64, size);
}

#[test]
fn a_name_must_be_of_the_kind_it_is_written_as() {
  let path: PathBuf = create_path("names");
  let mut writer: DbVolumeWriter = DbVolumeWriter::create(&path, None).expect("volume created");

  assert!(writer.write_entry("configs\\", &payload_of(b"", b"")).is_err());
  assert!(writer.write_directory("configs").is_err());
  assert!(writer.write_entry("configs\\ロゴ.ltx", &payload_of(b"", b"")).is_err());
  assert!(DbVolumeWriter::create(&path, Some("[header]\r\nentry_point = ロゴ\r\n")).is_err());
}
