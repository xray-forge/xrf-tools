use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use xrf_fs::{File, Metadata};
use xrf_testing::GeneratedResources;

use crate::source::XrayFileStamp;

/// Creates a file of `contents` in its own directory, modified `modified_ms` after the Unix epoch. Own directories keep
/// parallel tests from removing each other's files.
fn stamp_of(name: &str, contents: &str, modified_ms: u64) -> XrayFileStamp {
  let directory: PathBuf =
    GeneratedResources::create_dir(&format!("vfs/file_stamp/{name}")).expect("the directory is made");
  let path: PathBuf = directory.join(name);

  xrf_fs::write(&path, contents).expect("the file is written");

  let modified: SystemTime = UNIX_EPOCH + Duration::from_millis(modified_ms);

  File::options()
    .write(true)
    .open(&path)
    .and_then(|file| file.set_modified(modified))
    .expect("the file's time is set");

  let metadata: Metadata = xrf_fs::metadata(&path).expect("the file is there");

  XrayFileStamp::of(&metadata)
}

/// The fingerprint folds the millisecond time, rotated by 24 bits, over the size, matching the old texture stamp.
#[test]
fn folds_the_time_and_the_size_into_a_fingerprint() {
  let modified_ms: u64 = 1_700_000_000_123;
  let stamp: XrayFileStamp = stamp_of("folded.dds", "texels", modified_ms);

  assert_eq!(stamp.get_fingerprint(), modified_ms.rotate_left(24) ^ 6);
}

#[test]
fn compares_a_stamp_kept_as_its_parts_to_the_millisecond() {
  let stamp: XrayFileStamp = stamp_of("parts.dds", "texels", 1_700_000_000_123);
  let kept: XrayFileStamp = XrayFileStamp::from_parts(stamp.get_size(), stamp.get_modified_ms());

  assert_eq!(kept, stamp.to_milliseconds());
  assert_ne!(kept, XrayFileStamp::from_parts(7, stamp.get_modified_ms()));
  assert_eq!(XrayFileStamp::from_parts(6, 0).get_modified_ms(), 0);
}

#[test]
fn changes_the_fingerprint_with_the_size_or_the_time() {
  let stamp: XrayFileStamp = stamp_of("first.dds", "texels", 1_700_000_000_000);

  assert_ne!(
    stamp.get_fingerprint(),
    stamp_of("longer.dds", "more texels", 1_700_000_000_000).get_fingerprint()
  );
  assert_ne!(
    stamp.get_fingerprint(),
    stamp_of("later.dds", "texels", 1_700_000_001_000).get_fingerprint()
  );
}
