use xrf_game_archive::{Archived, StateEncoder, StateKeys, StateReadMode, StateReader};

use crate::file::save_preamble::SavePreamble;
use crate::tests::sample;
use crate::{SaveCompression, SaveFile, SaveHeader, SaveSummary};

#[test]
fn writes_a_save_and_reads_it_back_the_same() {
  let file: SaveFile = sample::file(1_765_000_000, 64 * 1024);
  let bytes: Vec<u8> = file.encode(SaveCompression::DEFAULT).expect("encoded");

  assert_eq!(bytes[..8], SavePreamble::MAGIC);
  assert!(bytes.len() < file.body.len(), "the body compresses");
  assert_eq!(SaveFile::decode(&bytes).expect("decoded"), file);
}

/// The front reads alone and leaves the reader at the body, so a list of saves never decompresses one.
#[test]
fn reads_the_summary_from_the_front_alone() {
  let file: SaveFile = sample::file(1_765_000_000, 4096);
  let bytes: Vec<u8> = file.encode(SaveCompression::DEFAULT).expect("encoded");
  let front: usize = bytes.len() - zstd_length(&bytes);
  let summary: SaveSummary = SaveSummary::read(&mut &bytes[..front]).expect("summary");

  assert_eq!(summary.header, file.header);
  assert_eq!(summary.thumbnail, file.thumbnail);
}

#[test]
fn reads_an_empty_body_and_no_thumbnail() {
  let mut file: SaveFile = sample::file(1, 0);

  file.thumbnail.clear();

  let bytes: Vec<u8> = file.encode(SaveCompression::DEFAULT).expect("encoded");

  assert_eq!(SaveFile::decode(&bytes).expect("decoded"), file);
}

/// One flipped byte anywhere is refused before anything is decoded: in the preamble, the header, the thumbnail or the
/// body.
#[test]
fn refuses_a_damaged_byte_in_each_part() {
  let file: SaveFile = sample::file(1_765_000_000, 4096);
  let bytes: Vec<u8> = file.encode(SaveCompression::DEFAULT).expect("encoded");
  let header: usize = SavePreamble::SIZE + 4;
  let thumbnail: usize = bytes.len() - zstd_length(&bytes) - 2;
  let body: usize = bytes.len() - 20;

  for (offset, expected) in [
    (2, "Not a save file"),
    (24, "preamble, header or thumbnail is damaged"),
    (header, "preamble, header or thumbnail is damaged"),
    (thumbnail, "preamble, header or thumbnail is damaged"),
    (body, "body is damaged"),
  ] {
    let mut damaged: Vec<u8> = bytes.clone();

    damaged[offset] ^= 0x40;

    let error: String = SaveFile::decode(&damaged).expect_err("refused").to_string();

    assert!(error.contains(expected), "byte {offset}: {error}");
  }
}

#[test]
fn refuses_a_truncated_file_and_bytes_past_its_body() {
  let bytes: Vec<u8> = sample::file(1, 4096).encode(SaveCompression::DEFAULT).expect("encoded");

  for (cut, expected) in [
    (10, "ends inside its preamble"),
    (SavePreamble::SIZE + 3, "ends inside its header"),
    (bytes.len() - 1, "body is"),
  ] {
    let error: String = SaveFile::decode(&bytes[..cut]).expect_err("refused").to_string();

    assert!(error.contains(expected), "cut at {cut}: {error}");
  }

  let mut longer: Vec<u8> = bytes;

  longer.push(0);

  assert!(SaveFile::decode(&longer).is_err());
}

#[test]
fn refuses_a_later_format_and_a_length_past_its_bound() {
  let bytes: Vec<u8> = sample::file(1, 16).encode(SaveCompression::DEFAULT).expect("encoded");
  let mut later: Vec<u8> = bytes.clone();

  later[8..12].copy_from_slice(&(SavePreamble::FORMAT + 1).to_le_bytes());

  let error: String = SaveFile::decode(&later).expect_err("refused").to_string();

  assert!(error.contains("newer than this game's"), "{error}");

  for (range, length) in [(12..16, u64::from(u32::MAX)), (28..36, SavePreamble::MAX_BODY + 1)] {
    let mut huge: Vec<u8> = bytes.clone();
    let width: usize = range.len();

    huge[range].copy_from_slice(&length.to_le_bytes()[..width]);

    let error: String = SaveFile::decode(&huge).expect_err("refused").to_string();

    assert!(error.contains("past what a save holds"), "{error}");
  }
}

/// A frame decompressing to more than its file declares is refused without growing past the declared length.
#[test]
fn refuses_a_body_longer_than_declared() {
  let compressed: Vec<u8> = SaveCompression::DEFAULT.compress(&[7; 4096]).expect("compressed");
  let error: String = SaveCompression::decompress(&compressed, 100)
    .expect_err("refused")
    .to_string();

  assert!(error.contains("where its file declares 100"), "{error}");
}

/// Every level writes a frame any level reads.
#[test]
fn reads_a_body_at_every_level_it_measures() {
  let file: SaveFile = sample::file(1, 32 * 1024);

  for level in [1, 3, 9, 19] {
    let bytes: Vec<u8> = file.encode(SaveCompression { level }).expect("encoded");

    assert_eq!(
      SaveFile::decode(&bytes).expect("decoded").body,
      file.body,
      "level {level}"
    );
  }
}

/// A header written by a later build, with a field this one does not know, still reads.
#[test]
fn reads_a_header_carrying_a_field_it_does_not_know() {
  #[derive(Archived)]
  struct LaterHeader {
    #[archived(required)]
    origin: crate::SaveOrigin,
    #[archived(required)]
    moment: crate::SaveMoment,
    #[archived(required)]
    digest: u64,
    difficulty: u32,
  }

  let header: SaveHeader = sample::file(1, 0).header;
  let later: LaterHeader = LaterHeader {
    origin: header.origin.clone(),
    moment: header.moment.clone(),
    digest: header.digest,
    difficulty: 3,
  };
  let keys: StateKeys<'_> = StateKeys::default();
  let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

  later.write(&mut encoder);

  let bytes: Vec<u8> = encoder.finish().expect("encoded");
  let read: SaveHeader = StateReader::new(&bytes, StateReadMode::Tolerant, &keys)
    .expect("reader")
    .read_whole()
    .expect("read");

  assert_eq!(read.origin, header.origin);
  assert_eq!(read.digest, header.digest);
  assert!(read.parts.is_empty());
  assert_eq!(later.difficulty, 3);
}

/// The compressed body's length, read from the preamble.
fn zstd_length(bytes: &[u8]) -> usize {
  let mut length: [u8; 8] = [0; 8];

  length.copy_from_slice(&bytes[20..28]);

  u64::from_le_bytes(length) as usize
}
