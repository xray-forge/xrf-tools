use std::path::Path;

/// Returns the extension of an engine or host file name as authored, without its dot.
///
/// Unlike `Path::extension`, a name starting with a dot is an extension rather than a hidden file: the engine loads the
/// Lua scripts `shaders\r1\.s` and `shaders\r2\.s`.
pub(crate) fn get_file_extension(name: &str) -> Option<&str> {
  // Searches from the end, so a separator found first means the last segment has no dot. All three characters are
  // ASCII, so the byte after the dot starts a character.
  let mark: usize = name.bytes().rposition(|byte| matches!(byte, b'.' | b'\\' | b'/'))?;

  (name.as_bytes()[mark] == b'.').then(|| &name[mark + 1..])
}

/// Returns the extension of a host path, read from its file name alone.
pub fn get_path_extension(path: &Path) -> Option<&str> {
  path
    .file_name()
    .and_then(|name| name.to_str())
    .and_then(get_file_extension)
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use xrf_testing::HostFilesystem;

  use super::{get_file_extension, get_path_extension};

  #[test]
  fn an_extension_is_whatever_follows_the_last_dot_of_the_last_segment() {
    assert_eq!(get_file_extension("configs\\system.ltx"), Some("ltx"));
    assert_eq!(get_file_extension("configs/system.ltx"), Some("ltx"));
    assert_eq!(get_file_extension("system.ltx"), Some("ltx"));
    assert_eq!(get_file_extension("meshes\\actor.anm1"), Some("anm1"));
    assert_eq!(get_file_extension("TEXTURES\\A.DDS"), Some("DDS"));
  }

  #[test]
  fn a_leading_dot_names_an_extension_because_the_engine_ships_one() {
    // Lua scripts the engine loads, which `Path::extension` treats as hidden files.
    assert_eq!(get_file_extension("shaders\\r1\\.s"), Some("s"));
    assert_eq!(get_file_extension(".s"), Some("s"));
  }

  #[test]
  fn a_dot_in_a_directory_name_is_not_the_extension_of_an_extensionless_file() {
    assert_eq!(get_file_extension("configs\\weapons.old\\readme"), None);
    assert_eq!(get_file_extension("gamedata\\spawns"), None);
  }

  #[test]
  fn an_empty_extension_is_what_a_trailing_dot_leaves() {
    assert_eq!(get_file_extension("readme."), Some(""));
  }

  #[test]
  fn reads_a_path_extension_off_the_file_name_alone() {
    assert_eq!(get_path_extension(Path::new("configs/system.ltx")), Some("ltx"));
    assert_eq!(get_path_extension(Path::new("system.ltx")), Some("ltx"));
    assert_eq!(get_path_extension(Path::new("shaders/r1/.s")), Some("s"));
    assert_eq!(get_path_extension(Path::new("out.json/pack")), None);
    assert_eq!(get_path_extension(Path::new("")), None);
  }

  #[test]
  fn reads_a_path_extension_through_a_parent_directory_that_is_not_valid_text() {
    // Converting the whole path with `to_str` fails here, though the file name is valid text.
    let directory: PathBuf = PathBuf::from(HostFilesystem::non_unicode_file_name());
    let path: PathBuf = directory.join("ak74.dds");

    assert!(path.to_str().is_none(), "the whole path has to be unreadable as text");
    assert_eq!(get_path_extension(&path), Some("dds"));
  }

  #[test]
  fn a_file_name_that_is_not_valid_text_carries_no_extension() {
    // A file name that is not text has no extension.
    let mut name: std::ffi::OsString = HostFilesystem::non_unicode_file_name();

    name.push(".dds");

    assert_eq!(get_path_extension(Path::new(&name)), None);
  }
}
