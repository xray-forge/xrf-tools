use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use xrf_collections::BTreeSet;
use xrf_error::{XrfError, XrfResult};

use crate::host_path::format_path;
use crate::staging::StagedFile;
use crate::written::generated_file::GeneratedFile;
use crate::written::generated_file_drift::GeneratedFileDrift;
use crate::written::generated_files_write::GeneratedFilesWrite;
use crate::written::written_files::WrittenFiles;

/// Files a command generates as a whole, such as a reference, and the rule for replacing an earlier output.
///
/// A generated file that starts with the header is a page. By the header a later run knows its own pages: it removes
/// those it no longer generates, and refuses, unless forced, a directory with pages of the same extensions that it did
/// not generate. A file without the header, such as a template to copy, is always replaced and never removed.
#[derive(Clone, Debug)]
pub struct GeneratedFiles {
  header: &'static str,
  files: Vec<GeneratedFile>,
}

impl GeneratedFiles {
  /// Creates the set of `files`, whose pages start with `header`.
  pub fn new(header: &'static str, files: Vec<GeneratedFile>) -> Self {
    Self { header, files }
  }

  pub fn len(&self) -> usize {
    self.files.len()
  }

  pub fn is_empty(&self) -> bool {
    self.files.is_empty()
  }

  /// Writes every file under `directory` and removes the stale pages of an earlier run.
  ///
  /// # Errors
  ///
  /// Returns an already-exists error, with nothing changed, when `directory` holds pages the command did not generate
  /// and `is_forced` is false; an IO error when a file cannot be listed, removed or written.
  pub fn write(&self, directory: &Path, is_forced: bool) -> XrfResult<GeneratedFilesWrite> {
    let mut report: GeneratedFilesWrite = GeneratedFilesWrite::default();
    let mut foreign: Vec<String> = Vec::new();

    for path in self.list_pages(directory)? {
      let is_replaced: bool = self.files.iter().any(|file| Self::is_same(&file.path, &path));

      if !self.is_generated(&directory.join(&path)) {
        if !is_replaced {
          report.kept.push(path.clone());
        }

        foreign.push(path);
      } else if !is_replaced {
        report.removed.push(path);
      }
    }

    if !is_forced && !foreign.is_empty() {
      return Err(XrfError::io(
        format!(
          "{} holds pages this command did not generate ({}); force it to write beside them, replacing those of a \
           generated page's name",
          format_path(directory),
          foreign.join(", ")
        ),
        ErrorKind::AlreadyExists,
      ));
    }

    for path in &report.removed {
      fs::remove_file(directory.join(path))?;
    }

    for file in &self.files {
      StagedFile::write_creating_directories(&directory.join(&file.path), file.text.as_bytes())?;
    }

    Ok(report)
  }

  /// Compares `directory` with the files, ignoring CRLF line endings, which a Windows checkout may have: the missing
  /// and outdated files in their order, then the unexpected pages by path.
  ///
  /// # Errors
  ///
  /// Returns an IO error when a directory cannot be listed.
  pub fn list_drift(&self, directory: &Path) -> XrfResult<Vec<GeneratedFileDrift>> {
    let mut drift: Vec<GeneratedFileDrift> = Vec::new();

    for file in &self.files {
      match fs::read_to_string(directory.join(&file.path)) {
        Ok(text) if text.replace("\r\n", "\n") == file.text => {}
        Ok(_) => drift.push(GeneratedFileDrift::Outdated(file.path.clone())),
        Err(_) => drift.push(GeneratedFileDrift::Missing(file.path.clone())),
      }
    }

    drift.extend(
      self
        .list_pages(directory)?
        .into_iter()
        .filter(|path| self.files.iter().all(|file| file.path != *path))
        .map(GeneratedFileDrift::Unexpected),
    );

    Ok(drift)
  }

  /// Lists the files on disk that could be pages, by path: those with a page's extension in a directory that a
  /// generated file goes to. Other directories are never read, as the output may be inside a large tree.
  fn list_pages(&self, directory: &Path) -> XrfResult<Vec<String>> {
    let folders: BTreeSet<&str> = self
      .files
      .iter()
      .map(|file| file.path.rfind('/').map_or("", |end| &file.path[..=end]))
      .collect();
    let extensions: BTreeSet<String> = self
      .files
      .iter()
      .filter(|file| file.text.starts_with(self.header))
      .filter_map(|file| Self::get_extension(Path::new(&file.path)))
      .collect();
    let found: Vec<PathBuf> = folders
      .into_iter()
      .fold(WrittenFiles::new(directory), WrittenFiles::with_family)
      .find_existing()?;
    let mut pages: Vec<String> = found
      .iter()
      .filter(|path| Self::get_extension(path).is_some_and(|extension| extensions.contains(&extension)))
      .filter(|path| path.is_file())
      .map(|path| {
        path
          .strip_prefix(directory)
          .unwrap_or(path)
          .to_string_lossy()
          .replace('\\', "/")
      })
      .collect();

    pages.sort();

    Ok(pages)
  }

  /// Returns whether the file at `path` is a page the command generated. One that does not read as text is not.
  fn is_generated(&self, path: &Path) -> bool {
    fs::read_to_string(path).is_ok_and(|text| text.starts_with(self.header))
  }

  /// Compares paths without case, as Windows and macOS file systems do.
  fn is_same(left: &str, right: &str) -> bool {
    left.to_lowercase() == right.to_lowercase()
  }

  fn get_extension(path: &Path) -> Option<String> {
    path
      .extension()
      .map(|extension| extension.to_string_lossy().to_lowercase())
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use xrf_error::XrfResult;
  use xrf_testing::GeneratedTree;

  use super::GeneratedFiles;
  use crate::written::generated_file::GeneratedFile;
  use crate::written::generated_file_drift::GeneratedFileDrift;
  use crate::written::generated_files_write::GeneratedFilesWrite;

  const HEADER: &str = "<!-- Generated -->";

  fn page(title: &str) -> String {
    format!("{HEADER}\n\n# {title}\n")
  }

  /// An index, a page in a folder and a template, which has no header.
  fn generate() -> GeneratedFiles {
    GeneratedFiles::new(
      HEADER,
      [
        ("README.md", page("Index")),
        ("kinds/item.md", page("Item")),
        ("kinds/templates/item.ltx", String::from("[item.my_item]\n")),
      ]
      .map(|(path, text)| GeneratedFile {
        path: String::from(path),
        text,
      })
      .to_vec(),
    )
  }

  fn fill(case: &str, files: &[(&str, &str)]) -> XrfResult<PathBuf> {
    Ok(GeneratedTree::fill(&format!("generated/{case}"), files)?)
  }

  fn read(directory: &Path, path: &str) -> XrfResult<String> {
    Ok(std::fs::read_to_string(directory.join(path))?)
  }

  #[test]
  fn writes_over_its_own_output_and_removes_only_its_stale_pages() -> XrfResult {
    let directory: PathBuf = fill(
      "stale",
      &[
        ("kinds/renamed.md", &page("Renamed")),
        ("kinds/notes.txt", "Notes"),
        ("kinds/templates/my_vest.ltx", "[item.my_vest]\n"),
        ("kinds/templates/item.ltx", "[item.edited]\n"),
        ("elsewhere/notes.md", "# Never read\n"),
      ],
    )?;

    assert_eq!(
      generate().write(&directory, false)?,
      GeneratedFilesWrite {
        removed: vec![String::from("kinds/renamed.md")],
        kept: Vec::new(),
      }
    );
    assert_eq!(generate().write(&directory, false)?, GeneratedFilesWrite::default());
    assert!(!directory.join("kinds/renamed.md").exists());
    assert_eq!(read(&directory, "README.md")?, page("Index"));
    assert_eq!(read(&directory, "kinds/templates/item.ltx")?, "[item.my_item]\n");
    assert_eq!(read(&directory, "kinds/templates/my_vest.ltx")?, "[item.my_vest]\n");

    Ok(())
  }

  #[test]
  fn refuses_pages_it_did_not_generate_unless_forced_and_then_replaces_only_its_own_names() -> XrfResult {
    let directory: PathBuf = fill(
      "foreign",
      &[
        ("README.md", "# By hand\n"),
        ("kinds/notes.md", "# Notes\n"),
        ("kinds/renamed.md", &page("Renamed")),
      ],
    )?;
    let error: String = generate()
      .write(&directory, false)
      .expect_err("pages it did not generate are there")
      .to_string();

    assert!(error.contains("(README.md, kinds/notes.md)"), "{error}");
    assert!(directory.join("kinds/renamed.md").is_file());
    assert_eq!(read(&directory, "README.md")?, "# By hand\n");

    assert_eq!(
      generate().write(&directory, true)?,
      GeneratedFilesWrite {
        removed: vec![String::from("kinds/renamed.md")],
        kept: vec![String::from("kinds/notes.md")],
      }
    );
    assert_eq!(read(&directory, "README.md")?, page("Index"));
    assert_eq!(read(&directory, "kinds/notes.md")?, "# Notes\n");

    Ok(())
  }

  #[test]
  fn lists_what_drifted_and_accepts_windows_line_endings() -> XrfResult {
    let directory: PathBuf = fill(
      "drift",
      &[
        ("README.md", &page("Index").replace('\n', "\r\n")),
        ("kinds/item.md", &page("Old item")),
        ("kinds/notes.md", "# Notes\n"),
      ],
    )?;

    assert_eq!(
      generate().list_drift(&directory)?,
      [
        GeneratedFileDrift::Outdated(String::from("kinds/item.md")),
        GeneratedFileDrift::Missing(String::from("kinds/templates/item.ltx")),
        GeneratedFileDrift::Unexpected(String::from("kinds/notes.md")),
      ]
    );

    generate().write(&directory, true)?;
    std::fs::remove_file(directory.join("kinds/notes.md"))?;
    assert!(generate().list_drift(&directory)?.is_empty());

    Ok(())
  }
}
