use std::path::PathBuf;

use super::fixtures::{create_noise, create_root, create_text, describe_refusal};
use crate::volume::ArchiveEntryCoding;
use crate::xrfdb::{XrfdbEncoder, XrfdbPayload, XrfdbPayloadLocation, XrfdbVolumeWriter};

#[test]
fn a_closed_size_holds_whatever_is_written() {
  let path: PathBuf = create_root("closed_size").join("sized.xrfdb");
  let payload: XrfdbPayload = XrfdbEncoder::new().encode(create_text(600_000));
  let mut writer: XrfdbVolumeWriter = XrfdbVolumeWriter::create(&path, "gamedata\\").expect("volume created");

  let expected: u64 = writer.get_closed_size_with("a.ltx", Some(&payload));
  let location: XrfdbPayloadLocation = writer.write_entry("a.ltx", &payload).expect("entry written");

  assert_eq!(writer.get_closed_size(), expected);

  let expected: u64 = writer.get_closed_size_with("b.ltx", None);

  writer.write_alias("b.ltx", &location).expect("alias written");

  assert_eq!(writer.get_closed_size(), expected);

  let limit: u64 = writer.get_closed_size();
  let size: u64 = writer.finish().expect("volume finished");

  assert!(size <= limit, "{size} of {limit}");
  assert_eq!(xrf_fs::metadata(&path).expect("the volume is there").len(), size);
}

#[test]
fn a_file_saving_less_than_an_eighth_stays_raw() {
  let mut encoder: XrfdbEncoder = XrfdbEncoder::new();
  // Noise but for a run of zeros, which is all that shrinks.
  let mut contents: Vec<u8> = create_noise(8000);

  contents[..900].fill(0);
  assert_eq!(encoder.encode(contents.clone()).get_coding(), ArchiveEntryCoding::Raw);

  contents[..1200].fill(0);

  let payload: XrfdbPayload = encoder.encode(contents.clone());

  assert_eq!(payload.get_coding(), ArchiveEntryCoding::Lz4);
  assert!(payload.get_stored().len() <= 7000);
  assert!(payload.get_contents() == contents);
}

#[test]
fn a_volume_left_unfinished_is_refused() {
  let path: PathBuf = create_root("unfinished").join("cut.xrfdb");
  let mut writer: XrfdbVolumeWriter = XrfdbVolumeWriter::create(&path, "").expect("volume created");

  writer
    .write_entry("a.ogg", &XrfdbPayload::new_raw(create_noise(100)))
    .expect("entry written");
  drop(writer);

  let error: String = describe_refusal(&path);

  assert!(error.contains("never finished"), "got: {error}");
}

#[test]
fn a_name_must_be_of_the_kind_it_is_written_as() {
  let path: PathBuf = create_root("names").join("named.xrfdb");
  let payload: XrfdbPayload = XrfdbPayload::new_raw(Vec::new());
  let mut writer: XrfdbVolumeWriter = XrfdbVolumeWriter::create(&path, "").expect("volume created");

  assert!(writer.write_entry("configs\\", &payload).is_err());
  assert!(writer.write_directory("configs").is_err());
  assert!(writer.write_entry(&"a".repeat(1 << 16), &payload).is_err());

  for prefix in ["gamedata", "gamedata/", "..\\", "C:\\", "\\"] {
    assert!(XrfdbVolumeWriter::create(&path, prefix).is_err(), "'{prefix}'");
  }
}
