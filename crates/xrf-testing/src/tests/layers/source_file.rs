use std::path::{Path, PathBuf};

use crate::tests::layers::module_use::ModuleUse;

/// A source file of a crate, outside its tests.
pub(super) struct SourceFile {
  /// Path within the crate's `src/`, with forward slashes.
  pub(super) path: String,
  pub(super) uses: Vec<ModuleUse>,
}

impl SourceFile {
  pub(super) fn new(path: &str, source: &str) -> Self {
    Self {
      path: String::from(path),
      uses: source
        .lines()
        .enumerate()
        .flat_map(|(index, line)| {
          Self::list_modules(line).map(move |module| ModuleUse {
            module: String::from(module),
            line: index + 1,
          })
        })
        .collect(),
    }
  }

  /// Reads every file of a module under `root`, a crate's `src/`. The crate's root file and its tests are in no module.
  pub(super) fn list_crate(root: &Path) -> Vec<Self> {
    let mut files: Vec<Self> = Vec::new();
    let mut directories: Vec<PathBuf> = vec![root.to_path_buf()];

    while let Some(directory) = directories.pop() {
      for entry in xrf_fs::read_dir(&directory).expect("a source directory") {
        let path: PathBuf = entry.expect("a source entry").path();
        let name: String = path
          .strip_prefix(root)
          .expect("a path within the root")
          .to_string_lossy()
          .replace('\\', "/");

        if path.is_dir() {
          if name != "tests" {
            directories.push(path);
          }
        } else if path.extension().is_some_and(|it| it == "rs") && name != "lib.rs" {
          files.push(Self::new(&name, &xrf_fs::read_to_string(&path).expect("a source file")));
        }
      }
    }

    files.sort_by(|left, right| left.path.cmp(&right.path));

    files
  }

  /// Returns the top module the file belongs to.
  pub(super) fn get_module(&self) -> &str {
    self
      .path
      .split_once('/')
      .map_or_else(|| self.path.trim_end_matches(".rs"), |(module, _)| module)
  }

  fn list_modules(line: &str) -> impl Iterator<Item = &str> {
    let code: &str = line.split("//").next().unwrap_or_default();

    let climbing: Option<&str> = code.contains("super::super::").then_some("");

    code
      .match_indices("crate::")
      .filter(|(at, _)| !code[..*at].ends_with(Self::is_word))
      .map(|(at, path)| {
        let rest: &str = &code[at + path.len()..];

        rest.split(|it: char| !Self::is_word(it)).next().unwrap_or_default()
      })
      .chain(climbing)
  }

  fn is_word(it: char) -> bool {
    it.is_alphanumeric() || it == '_'
  }
}
