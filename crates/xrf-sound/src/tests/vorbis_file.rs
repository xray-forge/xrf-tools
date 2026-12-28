use std::time::Duration;

use xrf_error::XrfResult;

use crate::tests::fixtures::{SAMPLES_COUNT, SERIAL, audio_packets, comment, identification, sound, sound_of};
use crate::vorbis::ogg_page_header::OggPageHeader;
use crate::vorbis::vorbis_file::VorbisFile;

#[test]
fn reads_the_headers_length_and_comments() -> XrfResult {
  let comments: Vec<Vec<u8>> = vec![vec![0x03, 0x3d], b"TITLE=shot".to_vec()];
  let file: VorbisFile = VorbisFile::read_from_bytes(&sound(&comments))?;

  assert_eq!(
    file,
    VorbisFile {
      channels: 2,
      sample_rate: 44_100,
      samples_count: SAMPLES_COUNT,
      comments,
    }
  );
  assert_eq!(file.get_duration(), Duration::from_nanos(68_027_210));

  Ok(())
}

#[test]
fn refuses_headers_libvorbis_does_not_open() {
  // libvorbis requires a set framing bit after both headers, and block sizes of 64 to 8192 samples with the short no
  // longer than the long.
  let unframed: Vec<u8> = sound_of(identification(0xB8), comment(&[], 0));
  let inverted_blocks: Vec<u8> = sound_of(identification(0x8B), comment(&[], 1));

  assert!(VorbisFile::read_from_bytes(&unframed).is_err());
  assert!(VorbisFile::read_from_bytes(&inverted_blocks).is_err());
}

#[test]
fn refuses_a_comment_header_shorter_than_its_comments() {
  let mut header: Vec<u8> = comment(&[b"TITLE=shot".to_vec()], 1);

  header.truncate(header.len() - 4);

  assert!(VorbisFile::read_from_bytes(&sound_of(identification(0xB8), header)).is_err());
}

#[test]
fn rewrites_the_comments_alone() -> XrfResult {
  let original: Vec<u8> = sound(&[b"first".to_vec(), b"TITLE=shot".to_vec()]);
  let written: Vec<u8> = VorbisFile::rewrite_comments(&original, |comments| comments[0] = vec![7; 24])?;

  assert_eq!(
    VorbisFile::read_from_bytes(&written)?,
    VorbisFile {
      comments: vec![vec![7; 24], b"TITLE=shot".to_vec()],
      ..VorbisFile::read_from_bytes(&original)?
    }
  );
  assert_eq!(audio_packets(&written), audio_packets(&original));

  Ok(())
}

#[test]
fn reads_the_comments_from_the_pages_the_headers_end_on_alone() -> XrfResult {
  let comments: Vec<Vec<u8>> = vec![vec![7; 24]];
  let whole: Vec<u8> = sound(&comments);
  let end: usize = OggPageHeader::find(&whole, 1, SERIAL).expect("the comment's page").end;

  assert!(end < whole.len());
  assert_eq!(VorbisFile::read_comments_from_head(&whole[..end])?, comments);
  assert!(
    VorbisFile::read_comments_from_head(&whole[..end - 1]).is_err(),
    "a head ending inside the comment's page"
  );
  assert!(VorbisFile::read_comments_from_head(b"no sound").is_err());

  Ok(())
}
