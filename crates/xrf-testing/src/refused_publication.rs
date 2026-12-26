use std::path::Path;

/// Check that a failed staged write keeps the previous file and leaves no staged file beside it.
/// `xrf_fs::StagingFaults` arms the failure.
pub struct RefusedPublication;

impl RefusedPublication {
  /// Asserts that `path` still holds `previous` and is alone in its directory.
  ///
  /// # Panics
  ///
  /// Panics when the file changed or its directory holds anything else.
  pub fn assert_left_previous(path: &Path, previous: &[u8]) {
    assert_eq!(
      xrf_fs::read(path).expect("Expected the previous file to remain"),
      previous,
      "a refused publication must leave the previous file"
    );

    let names: Vec<String> = xrf_fs::read_dir(path.parent().expect("Parent directory"))
      .expect("Expected the directory to be readable")
      .filter_map(Result::ok)
      .map(|entry| entry.file_name().to_string_lossy().into_owned())
      .collect();

    assert_eq!(
      names,
      vec![path.file_name().expect("File name").to_string_lossy().into_owned()],
      "a refused publication must clean up what it staged"
    );
  }
}
