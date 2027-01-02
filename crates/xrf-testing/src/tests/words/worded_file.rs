use std::path::{Path, PathBuf};

/// A file of a crate, whose path and text are held to the words.
pub(super) struct WordedFile {
  /// Path within the crate, with forward slashes.
  pub(super) path: String,
  /// Empty for a file that is not text.
  pub(super) text: String,
}

impl WordedFile {
  /// Extensions of the files whose text is read. Any other, such as a picture, is held to the words by its path alone.
  const TEXTS: &'static [&'static str] = &["json", "md", "rs", "toml", "wgsl"];

  /// Credits name the work they are for, so the rule leaves them alone.
  const CREDITS: &'static str = "THIRD_PARTY_NOTICES.md";

  pub(super) fn new(path: &str, text: &str) -> Self {
    Self {
      path: String::from(path),
      text: String::from(text),
    }
  }

  /// Lists every file of the crate in `root`.
  pub(super) fn list_crate(root: &Path) -> Vec<Self> {
    let mut files: Vec<Self> = Vec::new();
    let mut directories: Vec<PathBuf> = vec![root.to_path_buf()];

    while let Some(directory) = directories.pop() {
      for entry in xrf_fs::read_dir(&directory).expect("a crate directory") {
        let path: PathBuf = entry.expect("a crate entry").path();

        if path.is_dir() {
          directories.push(path);
        } else if !path.ends_with(Self::CREDITS) {
          let name: String = path
            .strip_prefix(root)
            .expect("a path within the root")
            .to_string_lossy()
            .replace('\\', "/");
          let is_text: bool = path
            .extension()
            .is_some_and(|it| Self::TEXTS.iter().any(|extension| it == *extension));
          let text: String = if is_text {
            xrf_fs::read_to_string(&path).expect("a text file")
          } else {
            String::new()
          };

          files.push(Self::new(&name, &text));
        }
      }
    }

    files.sort_by(|left, right| left.path.cmp(&right.path));

    files
  }
}
