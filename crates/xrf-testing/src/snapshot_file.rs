use std::io::ErrorKind;
use std::path::PathBuf;

/// A committed file holding what a test produced: a snapshot beside its test (`src/tests/snapshots/`) or a generated
/// file at its own path (`ENVIRONMENT.md`, generated shaders). A change to what the test produces fails it, writing
/// nothing, until someone decides the change is meant: a run with [`Self::VARIABLE`] set rewrites the file, whose diff
/// is then reviewed and committed.
pub struct SnapshotFile {
  /// Where the file is committed.
  path: PathBuf,
  /// What the test produced, which the file is to hold.
  contents: String,
}

impl SnapshotFile {
  /// The variable a run sets, to anything but `0`, to write the snapshot files its tests compare with.
  pub const VARIABLE: &str = "XRF_TEST_UPDATE_SNAPSHOTS";

  /// Number of differing lines a failure shows from the first.
  const SHOWN: usize = 3;

  /// The file at `path`, which is to hold `contents`.
  pub fn new(path: impl Into<PathBuf>, contents: impl Into<String>) -> Self {
    Self {
      path: path.into(),
      contents: contents.into(),
    }
  }

  /// Holds the file to its contents, read with its line endings as `\n`; with [`Self::VARIABLE`] set, writes the
  /// contents there instead when they differ, and says so.
  ///
  /// # Panics
  ///
  /// Panics when the file is missing or differs, and when it cannot be read or written.
  pub fn keep(self) {
    Self::keep_all([self]);
  }

  /// Holds every file of `files` as [`Self::keep`] does, failing once for all that differ.
  ///
  /// # Panics
  ///
  /// Panics when a file is missing or differs, and when one cannot be read or written.
  pub fn keep_all(files: impl IntoIterator<Item = Self>) {
    let is_updating: bool = std::env::var(Self::VARIABLE).is_ok_and(|value| value != "0");
    let files: Vec<Self> = files.into_iter().collect();

    Self::settle(&files, is_updating);
  }

  /// Compares each of `files` with what is committed, writing those that differ when `is_updating` asks and failing
  /// with every difference otherwise.
  #[expect(
    clippy::print_stderr,
    reason = "a written snapshot is test output, which the test harness captures from stderr"
  )]
  fn settle(files: &[Self], is_updating: bool) {
    let mut drifts: Vec<String> = Vec::new();

    for file in files {
      let Some(drift) = file.read_drift() else {
        continue;
      };

      if is_updating {
        file.write();
        eprintln!(
          "Wrote snapshot {}: review its diff before committing it",
          file.path.display()
        );
      } else {
        drifts.push(drift);
      }
    }

    assert!(
      drifts.is_empty(),
      "{}\nIf the change is meant, rerun with {}=1 and review the diff before committing it",
      drifts.join("\n"),
      Self::VARIABLE
    );
  }

  /// Says how the committed file differs from the contents, `None` when it holds them.
  fn read_drift(&self) -> Option<String> {
    let kept: String = match xrf_fs::read_to_string(&self.path) {
      Ok(kept) => kept.replace("\r\n", "\n"),
      Err(error) if error.kind() == ErrorKind::NotFound => {
        return Some(format!("snapshot {} is missing", self.path.display()));
      }
      Err(error) => panic!("snapshot {} does not read: {error}", self.path.display()),
    };

    (kept != self.contents).then(|| {
      format!(
        "snapshot {} differs from what the test produced:\n{}",
        self.path.display(),
        Self::describe_difference(&kept, &self.contents)
      )
    })
  }

  /// Writes the contents to the file, with its parent directories.
  fn write(&self) {
    if let Some(parent) = self.path.parent() {
      xrf_fs::create_dir_all(parent).expect("the snapshot's directory is made");
    }

    xrf_fs::write(&self.path, &self.contents).expect("the snapshot is writable");
  }

  /// Returns the first differing lines of `kept` and `actual`, each pair as `-` kept and `+` produced, with its line.
  fn describe_difference(kept: &str, actual: &str) -> String {
    let kept: Vec<&str> = kept.lines().collect();
    let actual: Vec<&str> = actual.lines().collect();
    let first: usize = kept
      .iter()
      .zip(&actual)
      .take_while(|(left, right)| left == right)
      .count();
    let mut lines: Vec<String> = vec![format!("first difference at line {}:", first + 1)];
    let differing: Vec<usize> = (first..kept.len().max(actual.len()))
      .filter(|index| kept.get(*index) != actual.get(*index))
      .take(Self::SHOWN)
      .collect();

    for index in &differing {
      lines.push(format!("- {}: {}", index + 1, kept.get(*index).unwrap_or(&"(no line)")));
      lines.push(format!(
        "+ {}: {}",
        index + 1,
        actual.get(*index).unwrap_or(&"(no line)")
      ));
    }

    if differing.is_empty() {
      lines.push(String::from("only the final line ending differs"));
    }

    lines.join("\n")
  }
}

#[cfg(test)]
mod tests {
  use std::any::Any;
  use std::panic;
  use std::path::PathBuf;

  use crate::generated_resources::GeneratedResources;
  use crate::snapshot_file::SnapshotFile;

  /// Settles `files` as a run without the variable does, answering its failure's message.
  fn fail(files: &[SnapshotFile]) -> String {
    let payload: Box<dyn Any + Send> =
      panic::catch_unwind(|| SnapshotFile::settle(files, false)).expect_err("a stale snapshot fails");

    payload
      .downcast_ref::<String>()
      .cloned()
      .expect("the failure is a message")
  }

  #[test]
  fn fails_on_a_missing_or_stale_file_writing_nothing_unless_updating() {
    let directory: PathBuf = GeneratedResources::create_dir("snapshot_file/one").expect("the directory is made");
    let path: PathBuf = directory.join("snapshots").join("help.txt");
    let first = || [SnapshotFile::new(&path, "first\n")];
    let second = || [SnapshotFile::new(&path, "second\n")];

    assert!(fail(&first()).contains("is missing"));
    assert!(!path.exists(), "a missing file is not written unasked");

    SnapshotFile::settle(&first(), true);
    assert_eq!(xrf_fs::read_to_string(&path).expect("written"), "first\n");
    SnapshotFile::settle(&first(), false);

    assert!(fail(&second()).contains(SnapshotFile::VARIABLE));
    assert_eq!(
      xrf_fs::read_to_string(&path).expect("kept"),
      "first\n",
      "a stale file is kept unasked"
    );

    SnapshotFile::settle(&second(), true);
    assert_eq!(xrf_fs::read_to_string(&path).expect("written"), "second\n");
    SnapshotFile::settle(&second(), false);
  }

  #[test]
  fn fails_once_naming_every_stale_file_and_reads_crlf_as_lf() {
    let directory: PathBuf = GeneratedResources::create_dir("snapshot_file/all").expect("the directory is made");

    xrf_fs::write(directory.join("kept.txt"), "a\r\nb\r\n").expect("written");
    xrf_fs::write(directory.join("stale.txt"), "a\n").expect("written");

    let message: String = fail(&[
      SnapshotFile::new(directory.join("kept.txt"), "a\nb\n"),
      SnapshotFile::new(directory.join("stale.txt"), "b\n"),
      SnapshotFile::new(directory.join("missing.txt"), "c\n"),
    ]);

    assert!(!message.contains("kept.txt"), "{message}");
    assert!(message.contains("stale.txt differs"), "{message}");
    assert!(message.contains("missing.txt is missing"), "{message}");
  }

  #[test]
  fn shows_the_first_differing_lines() {
    assert_eq!(
      SnapshotFile::describe_difference("a\nb\nc\n", "a\nx\n"),
      "first difference at line 2:\n- 2: b\n+ 2: x\n- 3: c\n+ 3: (no line)"
    );
    assert_eq!(
      SnapshotFile::describe_difference("a\nb\nc\nd\n", "x\nb\ny\nd\n"),
      "first difference at line 1:\n- 1: a\n+ 1: x\n- 3: c\n+ 3: y"
    );
    assert_eq!(
      SnapshotFile::describe_difference("a\n", "a"),
      "first difference at line 2:\nonly the final line ending differs"
    );
  }
}
