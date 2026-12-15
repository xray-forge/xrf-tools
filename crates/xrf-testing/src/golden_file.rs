use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// A committed file holding what a surface printed, so a change to that surface fails its test until someone decides
/// it is meant: a run with [`Self::VARIABLE`] set rewrites the file, whose diff is then reviewed and committed.
pub struct GoldenFile;

impl GoldenFile {
  /// The variable a run sets, to anything but `0`, to write the golden files its tests compare with.
  pub const VARIABLE: &str = "XRF_TEST_UPDATE_GOLDEN";

  /// Number of differing lines a failure shows from the first.
  const SHOWN: usize = 3;

  /// Holds `actual` to golden file `name` in `directory`, read with its line endings as `\n`; with
  /// [`Self::VARIABLE`] set, writes `actual` there instead and says so.
  ///
  /// # Panics
  ///
  /// Panics when the file is missing or differs from `actual`, and when it cannot be read or written.
  pub fn keep<P: AsRef<Path>>(directory: P, name: &str, actual: &str) {
    let update: bool = std::env::var(Self::VARIABLE).is_ok_and(|value| value != "0");

    Self::compare(directory.as_ref(), name, actual, update);
  }

  /// Compares `actual` with golden file `name` in `directory`, writing it when `update` asks and it differs.
  #[expect(
    clippy::print_stderr,
    reason = "a written golden file is test output, which the test harness captures from stderr"
  )]
  fn compare(directory: &Path, name: &str, actual: &str, update: bool) {
    let path: PathBuf = directory.join(name);
    let kept: Option<String> = match fs::read_to_string(&path) {
      Ok(kept) => Some(kept.replace("\r\n", "\n")),
      Err(error) if error.kind() == ErrorKind::NotFound => None,
      Err(error) => panic!("golden file {} does not read: {error}", path.display()),
    };

    if kept.as_deref() == Some(actual) {
      return;
    }

    if update {
      fs::create_dir_all(directory).expect("the golden directory is made");
      fs::write(&path, actual).expect("the golden file is writable");
      eprintln!(
        "Wrote golden file {}: review its diff before committing it",
        path.display()
      );

      return;
    }

    let found: String = match kept {
      Some(kept) => format!(
        "differs from what the test printed:\n{}",
        Self::describe_difference(&kept, actual)
      ),
      None => String::from("is missing"),
    };

    panic!(
      "golden file {} {found}\nIf the change is meant, rerun with {}=1 and review the file's diff before committing it",
      path.display(),
      Self::VARIABLE
    );
  }

  /// Returns the first differing lines of `kept` and `actual`, each pair as `-` kept and `+` printed.
  fn describe_difference(kept: &str, actual: &str) -> String {
    let kept: Vec<&str> = kept.lines().collect();
    let actual: Vec<&str> = actual.lines().collect();
    let first: usize = kept
      .iter()
      .zip(&actual)
      .take_while(|(left, right)| left == right)
      .count();
    let end: usize = (first + Self::SHOWN).min(kept.len().max(actual.len()));
    let mut lines: Vec<String> = vec![format!("first difference at line {}:", first + 1)];

    for index in first..end {
      lines.push(format!("- {}", kept.get(index).unwrap_or(&"(no line)")));
      lines.push(format!("+ {}", actual.get(index).unwrap_or(&"(no line)")));
    }

    if first == end {
      lines.push(String::from("only the final line ending differs"));
    }

    lines.join("\n")
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;
  use std::{fs, panic};

  use crate::generated_resources::GeneratedResources;
  use crate::golden_file::GoldenFile;

  #[test]
  fn fails_on_a_missing_or_stale_file_writing_nothing_unless_updating() {
    let directory: PathBuf = GeneratedResources::create_dir("golden_file").expect("the directory is made");
    let path: PathBuf = directory.join("help.txt");

    assert!(panic::catch_unwind(|| GoldenFile::compare(&directory, "help.txt", "first\n", false)).is_err());
    assert!(!path.exists(), "a missing file is not written unasked");

    GoldenFile::compare(&directory, "help.txt", "first\n", true);
    assert_eq!(fs::read_to_string(&path).expect("written"), "first\n");
    GoldenFile::compare(&directory, "help.txt", "first\n", false);

    assert!(panic::catch_unwind(|| GoldenFile::compare(&directory, "help.txt", "second\n", false)).is_err());
    assert_eq!(
      fs::read_to_string(&path).expect("kept"),
      "first\n",
      "a stale file is kept unasked"
    );

    GoldenFile::compare(&directory, "help.txt", "second\n", true);
    assert_eq!(fs::read_to_string(&path).expect("written"), "second\n");
  }

  #[test]
  fn shows_the_first_differing_lines() {
    assert_eq!(
      GoldenFile::describe_difference("a\nb\nc\n", "a\nx\n"),
      "first difference at line 2:\n- b\n+ x\n- c\n+ (no line)"
    );
    assert_eq!(
      GoldenFile::describe_difference("a\n", "a"),
      "first difference at line 2:\nonly the final line ending differs"
    );
  }
}
