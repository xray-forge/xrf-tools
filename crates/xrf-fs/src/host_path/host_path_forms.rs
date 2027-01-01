use std::borrow::Cow;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::path::{Component, Path, PathBuf};

use xrf_error::XrfResult;

struct HostPath<'a> {
  path: Option<&'a Path>,
  fallback: &'a str,
}

impl Display for HostPath<'_> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    match self.path {
      Some(path) => Display::fmt(&path.display(), formatter),
      None => formatter.write_str(self.fallback),
    }
  }
}

/// Renders a host path for display, with native separators. The output is lossy for a name that is not valid Unicode.
#[inline]
pub fn format_path<P: AsRef<Path> + ?Sized>(path: &P) -> impl Display + '_ {
  HostPath {
    path: Some(path.as_ref()),
    fallback: "",
  }
}

/// Renders a host path for display, or `fallback` when it is absent.
#[inline]
pub fn format_path_or<'a, P: AsRef<Path> + ?Sized>(path: Option<&'a P>, fallback: &'a str) -> impl Display + 'a {
  HostPath {
    path: path.map(AsRef::as_ref),
    fallback,
  }
}

/// Renders a host path with forward slashes, for a wire contract or a report key.
#[inline]
pub fn format_portable_path<T: AsRef<Path>>(path: T) -> String {
  let text: Cow<'_, str> = path.as_ref().to_string_lossy();

  // A Unix path rarely holds a backslash, so its text is usually portable already.
  if text.contains('\\') {
    text.replace('\\', "/")
  } else {
    text.into_owned()
  }
}

/// Resolves a path against the current directory lexically, without reading the filesystem or following links.
///
/// # Errors
///
/// Returns an IO error when the path is relative and the current directory cannot be read, or when Windows refuses it.
pub fn resolve_absolute_path<T: AsRef<Path>>(path: T) -> XrfResult<PathBuf> {
  let path: &Path = path.as_ref();
  // An empty path is the current directory. One such as `C:name` starts from the current directory of its drive.
  let absolute: PathBuf = if path.as_os_str().is_empty() {
    std::env::current_dir()?
  } else {
    std::path::absolute(path)?
  };
  let mut normalized: PathBuf = PathBuf::with_capacity(absolute.as_os_str().len());

  for component in absolute.components() {
    match component {
      Component::CurDir => {}
      // A root has no parent, so `pop` leaves it alone.
      Component::ParentDir => {
        normalized.pop();
      }
      _ => normalized.push(component.as_os_str()),
    }
  }

  Ok(normalized)
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use super::{format_path, format_path_or, format_portable_path, resolve_absolute_path};

  #[test]
  fn renders_separators_the_same_way_on_every_platform() {
    assert_eq!(
      format_portable_path(PathBuf::from("configs").join("gameplay").join("dialogs.xml")),
      "configs/gameplay/dialogs.xml"
    );
    assert_eq!(format_portable_path("already/portable"), "already/portable");
    assert_eq!(format_portable_path(""), "");
  }

  #[test]
  fn renders_a_host_path_with_native_separators() {
    let path: PathBuf = PathBuf::from("configs").join("gameplay").join("dialogs.xml");

    assert_eq!(format_path(&path).to_string(), path.display().to_string());
    assert_eq!(format_path(Path::new("system.ltx")).to_string(), "system.ltx");
    assert_eq!(format_path("system.ltx").to_string(), "system.ltx");
  }

  #[test]
  fn renders_an_empty_path_as_nothing() {
    assert_eq!(format_path("").to_string(), "");
  }

  #[test]
  fn keeps_a_backslash_that_is_part_of_the_name() {
    // On Unix a backslash is an ordinary character and must survive.
    assert_eq!(format_path("configs\\system.ltx").to_string(), "configs\\system.ltx");
  }

  #[test]
  fn names_the_absent_path_with_the_supplied_word() {
    assert_eq!(
      format_path_or(Some(Path::new("system.ltx")), "virtual").to_string(),
      "system.ltx"
    );
    assert_eq!(format_path_or(None::<&Path>, "virtual").to_string(), "virtual");
    assert_eq!(format_path_or(None::<&Path>, "").to_string(), "");
  }

  #[test]
  fn resolves_a_relative_path_against_the_current_directory() {
    let current: PathBuf = std::env::current_dir().expect("a current directory");

    assert_eq!(
      resolve_absolute_path("packed").expect("resolves"),
      current.join("packed")
    );
    assert_eq!(resolve_absolute_path("").expect("resolves"), current);
  }

  #[test]
  fn folds_the_components_that_only_name_a_place_indirectly() {
    let current: PathBuf = std::env::current_dir().expect("a current directory");

    assert_eq!(
      resolve_absolute_path(Path::new(".").join("out").join("..").join("packed")).expect("resolves"),
      current.join("packed")
    );
  }

  #[test]
  fn keeps_an_absolute_path_absolute_without_touching_the_filesystem() {
    let root: PathBuf = std::env::current_dir()
      .expect("a current directory")
      .ancestors()
      .last()
      .expect("a root")
      .to_path_buf();
    let absent: PathBuf = root.join("no_such_directory").join("gamedata");

    assert!(!absent.exists(), "the case worth covering is a path that is not there");
    assert_eq!(resolve_absolute_path(&absent).expect("resolves"), absent);
  }

  #[test]
  fn never_climbs_past_the_root() {
    let root: PathBuf = std::env::current_dir()
      .expect("a current directory")
      .ancestors()
      .last()
      .expect("a root")
      .to_path_buf();

    assert_eq!(
      resolve_absolute_path(root.join("..").join("..")).expect("resolves"),
      root
    );
  }

  /// A Unix file name is bytes, so a valid path may not be valid Unicode.
  #[test]
  #[cfg(unix)]
  fn renders_a_path_that_is_not_valid_unicode() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let path: PathBuf = PathBuf::from(OsStr::from_bytes(b"configs/\xff_broken.ltx"));

    assert!(path.to_str().is_none());
    assert_eq!(format_path(&path).to_string(), "configs/\u{fffd}_broken.ltx");
    assert_eq!(
      format_path_or(Some(&path), "virtual").to_string(),
      "configs/\u{fffd}_broken.ltx"
    );
  }
}
