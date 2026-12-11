use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_testing::GeneratedTree;

use crate::host_path::{HostRelativePath, format_path};
use crate::source::{DirectorySource, FileSource};

#[test]
fn reads_each_file_from_the_first_root_holding_it() -> XrfResult {
  let first: PathBuf = GeneratedTree::fill_with("source/first", &["trees/leaf.thm"], "first")?;
  let second: PathBuf = GeneratedTree::fill_with("source/second", &["trees/leaf.thm", "trees/bark.thm"], "second")?;
  let source: DirectorySource = DirectorySource::new(vec![first.clone(), second.clone()]);
  let read = |name: &str| -> XrfResult<Option<String>> {
    Ok(
      source
        .read(&HostRelativePath::new_file(name, "Texture")?)?
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned()),
    )
  };

  assert_eq!(read("trees\\leaf.thm")?.as_deref(), Some("first"));
  assert_eq!(read("trees/bark.thm")?.as_deref(), Some("second"));
  assert_eq!(read("trees\\missing.thm")?, None);
  assert_eq!(read("trees")?, None, "a directory is no file");
  assert_eq!(
    source.describe(),
    format!("{}, {}", format_path(&first), format_path(&second))
  );
  assert_eq!(source.get_roots(), [first, second]);
  assert_eq!(DirectorySource::default().describe(), "no directory");
  assert_eq!(
    DirectorySource::default().read(&HostRelativePath::new_file("a", "File")?)?,
    None
  );

  Ok(())
}
