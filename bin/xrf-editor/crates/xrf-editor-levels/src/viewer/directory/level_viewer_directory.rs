use std::path::{Path, PathBuf};

use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_fs::HostFileName;

/// Directory of the level viewer's files in the application's data, `level-viewer/<directory>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LevelViewerDirectory {
  Views,
  Screenshots,
  Sequences,
  Recordings,
}

impl LevelViewerDirectory {
  /// Extension of a screenshot's image.
  pub(crate) const SCREENSHOT_EXTENSION: &'static str = "png";

  pub(crate) const RECORDING_EXTENSION: &'static str = "mp4";

  /// Extension of the report beside a screenshot.
  pub(crate) const REPORT_EXTENSION: &'static str = "json";

  /// Extension of a level view's file.
  pub(crate) const VIEW_EXTENSION: &'static str = "json";

  /// Extension of the annotations beside a level map.
  pub(crate) const ANNOTATIONS_EXTENSION: &'static str = "svg";

  fn get_name(self) -> &'static str {
    match self {
      Self::Views => "views",
      Self::Screenshots => "screenshots",
      Self::Sequences => "sequences",
      Self::Recordings => "recordings",
    }
  }

  /// Returns the directory's path under the first application data directory the page can address, without creating it.
  ///
  /// # Errors
  ///
  /// Returns an error when no data directory has a Unicode path.
  pub(crate) fn get_path(self, directories: &EditorDirectories) -> TauriResult<PathBuf> {
    let root: String = directories
      .get_app_data_root()
      .ok_or_else(|| String::from("No application data directory has a Unicode path"))?;

    Ok(PathBuf::from(root).join("level-viewer").join(self.get_name()))
  }

  /// Creates `directory` when missing and returns it. It accesses the disk, so it runs on the pool.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory cannot be created.
  pub(crate) fn make(directory: PathBuf) -> TauriResult<PathBuf> {
    xrf_fs::create_dir_all(&directory).map_err(|error| format!("Failed to make '{}': {error}", directory.display()))?;

    Ok(directory)
  }

  /// Requires `path` to be a screenshot's image directly in the screenshots directory, the only files there the page
  /// may write, read, copy or delete.
  ///
  /// Only the path is checked.
  ///
  /// # Errors
  ///
  /// Returns an error for any other path, or when the directory has no usable path.
  pub(crate) fn require_screenshot(directories: &EditorDirectories, path: &Path) -> TauriResult {
    if Self::is_screenshot(&Self::Screenshots.get_path(directories)?, path) {
      Ok(())
    } else {
      Err(format!("'{}' is not a screenshot of the level viewer", path.display()))
    }
  }

  /// Requires `path` to be a video directly in the recordings directory, the only files there the page may delete.
  ///
  /// Only the path is checked.
  ///
  /// # Errors
  ///
  /// Returns an error for any other path, or when the directory has no usable path.
  pub(crate) fn require_recording(directories: &EditorDirectories, path: &Path) -> TauriResult {
    if Self::is_recording(&Self::Recordings.get_path(directories)?, path) {
      Ok(())
    } else {
      Err(format!("'{}' is not a recording of the level viewer", path.display()))
    }
  }

  /// Requires a view file to be a JSON one, the only kind the page may write or read at a path from a file dialog.
  ///
  /// # Errors
  ///
  /// Returns an error for a path that is not a JSON file.
  pub(crate) fn require_view_file(path: &Path) -> TauriResult {
    if path.file_stem().is_some()
      && path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(Self::VIEW_EXTENSION))
    {
      Ok(())
    } else {
      Err(format!("'{}' is not a level view's JSON file", path.display()))
    }
  }

  /// Returns the first free path in the screenshots directory (`directory`) for a screenshot named `name`, adding `-2`,
  /// `-3` and so on when the name is taken.
  ///
  /// # Errors
  ///
  /// Returns an error when `name` is not a valid Windows file name, or starts with a dot.
  pub(crate) fn find_free_screenshot(directory: &Path, name: &str) -> TauriResult<PathBuf> {
    Self::find_free(directory, name, Self::SCREENSHOT_EXTENSION, "screenshot")
  }

  /// Returns the first free path in the recordings directory (`directory`) for a recording named `name`, numbered as
  /// screenshots are.
  ///
  /// # Errors
  ///
  /// Returns an error when `name` is not a valid Windows file name, or starts with a dot.
  #[cfg(windows)]
  pub(crate) fn find_free_recording(directory: &Path, name: &str) -> TauriResult<PathBuf> {
    Self::find_free(directory, name, Self::RECORDING_EXTENSION, "recording")
  }

  /// Returns the first free path in `directory` for `name` with `extension`, adding `-2`, `-3` and so on when the name
  /// is taken.
  fn find_free(directory: &Path, name: &str, extension: &str, what: &str) -> TauriResult<PathBuf> {
    let name: HostFileName = HostFileName::new(name, &format!("A {what}'s name"))?;

    if name.as_str().contains(['*', '?', '"', '<', '>', '|']) || name.as_str().starts_with('.') {
      return Err(format!("'{name}' is not a {what}'s name"));
    }

    (1..=u32::MAX)
      .map(|index: u32| {
        let stem: String = if index == 1 {
          name.to_string()
        } else {
          format!("{name}-{index}")
        };

        directory.join(format!("{stem}.{extension}"))
      })
      .find(|path: &PathBuf| !path.exists())
      .ok_or_else(|| format!("No free name for the {what} '{name}'"))
  }

  /// Returns the path of a new sequence's directory named `name` in the sequences directory (`directory`), so no two
  /// sequences mix their frames.
  ///
  /// # Errors
  ///
  /// Returns an error when `name` is not a valid Windows file name or starts with a dot, or when that sequence exists.
  pub(crate) fn find_new_sequence(directory: &Path, name: &str) -> TauriResult<PathBuf> {
    let name: HostFileName = HostFileName::new(name, "A sequence's name")?;

    if name.as_str().contains(['*', '?', '"', '<', '>', '|']) || name.as_str().starts_with('.') {
      return Err(format!("'{name}' is not a sequence's name"));
    }

    let path: PathBuf = directory.join(name.as_str());

    if path.exists() {
      return Err(format!(
        "A sequence named '{name}' was written already, in '{}'",
        path.display()
      ));
    }

    Ok(path)
  }

  /// Returns the path of the report beside the screenshot at `path`.
  pub(crate) fn get_report_path(path: &Path) -> PathBuf {
    path.with_extension(Self::REPORT_EXTENSION)
  }

  /// Returns the path of the annotations beside the level map at `path`.
  pub(crate) fn get_annotations_path(path: &Path) -> PathBuf {
    path.with_extension(Self::ANNOTATIONS_EXTENSION)
  }

  /// Returns whether `path` is an image directly in the screenshots directory (`directory`).
  pub(crate) fn is_screenshot(directory: &Path, path: &Path) -> bool {
    Self::is_in(directory, path, Self::SCREENSHOT_EXTENSION)
  }

  pub(crate) fn is_recording(directory: &Path, path: &Path) -> bool {
    Self::is_in(directory, path, Self::RECORDING_EXTENSION)
  }

  fn is_in(directory: &Path, path: &Path, extension: &str) -> bool {
    path.parent() == Some(directory)
      && path.file_name().is_some()
      && path
        .extension()
        .is_some_and(|found| found.eq_ignore_ascii_case(extension))
  }
}
