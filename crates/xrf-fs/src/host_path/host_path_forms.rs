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

/// Render a host path the way it is shown to a person: platform-native separators, and the lossy
/// substitution `Path::display` already performs for a name that is not valid Unicode.
#[inline]
pub fn format_path<P: AsRef<Path> + ?Sized>(path: &P) -> impl Display + '_ {
  HostPath {
    path: Some(path.as_ref()),
    fallback: "",
  }
}

/// Render a host path that may be absent, naming the absent case explicitly.
#[inline]
pub fn format_path_or<'a, P: AsRef<Path> + ?Sized>(path: Option<&'a P>, fallback: &'a str) -> impl Display + 'a {
  HostPath {
    path: path.map(AsRef::as_ref),
    fallback,
  }
}

/// Render a host path with forward slashes, for a wire contract or a report key.
#[inline]
pub fn format_portable_path<T: AsRef<Path>>(path: T) -> String {
  let text: Cow<'_, str> = path.as_ref().to_string_lossy();

  // A Unix path rarely holds a backslash, and then the text is already portable.
  if text.contains('\\') {
    text.replace('\\', "/")
  } else {
    text.into_owned()
  }
}

/// Resolve a host path to an absolute one, against the current directory and without consulting the filesystem.
///
/// # Errors
///
/// Returns an IO error when the path is relative and the current directory cannot be read.
pub fn resolve_absolute_path<T: AsRef<Path>>(path: T) -> XrfResult<PathBuf> {
  let path: &Path = path.as_ref();
  // The current directory is already absolute and holds no `.` or `..`, so only the relative part is folded onto it.
  let mut normalized: PathBuf = if path.is_absolute() {
    PathBuf::with_capacity(path.as_os_str().len())
  } else {
    std::env::current_dir()?
  };

  for component in path.components() {
    match component {
      Component::CurDir => {}
      // A root has no parent, so `pop` leaves it alone rather than climbing past it.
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
    // Only Windows reads this as a separator; on Unix it is an ordinary character and must survive.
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

  /// A Unix filename is bytes, not text, so it can be a valid path and still not be valid Unicode.
  /// `to_str` returns `None` for it; rendering must still answer.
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
