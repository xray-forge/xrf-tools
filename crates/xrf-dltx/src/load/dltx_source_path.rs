/// Splitting of the path a document source names a config by.
///
/// Such a path is a logical one from a VFS or a host path for a file read by path, so both `\` and `/` split it, as in
/// [`xrf_ltx::Ltx::directory_of`]. `XrayLogicalPath` would turn a host path into an engine one.
pub(crate) struct DltxSourcePath;

impl DltxSourcePath {
  const SEPARATORS: [char; 2] = ['\\', '/'];

  /// Returns the last segment, or the whole path when it has no separator.
  pub(crate) fn file_name_of(path: &str) -> &str {
    match path.rfind(Self::SEPARATORS) {
      Some(index) => &path[index + 1..],
      None => path,
    }
  }

  /// Returns everything before the last separator, or an empty string for a top-level config.
  pub(crate) fn directory_of(path: &str) -> &str {
    match path.rfind(Self::SEPARATORS) {
      Some(index) => &path[..index],
      None => "",
    }
  }

  /// Returns the path of the file `name` beside `path`, using the separator `path` already uses.
  pub(crate) fn sibling_of(path: &str, name: &str) -> String {
    match path.rfind(Self::SEPARATORS) {
      Some(index) => format!("{}{name}", &path[..=index]),
      None => String::from(name),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::DltxSourcePath;

  #[test]
  fn splits_a_nested_path() {
    assert_eq!(
      DltxSourcePath::directory_of("configs\\items\\w_ak74.ltx"),
      "configs\\items"
    );
    assert_eq!(DltxSourcePath::file_name_of("configs\\items\\w_ak74.ltx"), "w_ak74.ltx");
  }

  #[test]
  fn a_top_level_config_has_no_directory() {
    assert_eq!(DltxSourcePath::directory_of("system.ltx"), "");
    assert_eq!(DltxSourcePath::file_name_of("system.ltx"), "system.ltx");
    assert_eq!(
      DltxSourcePath::sibling_of("system.ltx", "mod_system_a.ltx"),
      "mod_system_a.ltx"
    );
  }

  #[test]
  fn splits_a_host_path_at_either_separator() {
    // A file read by path has a host path, which on Linux never uses a backslash.
    assert_eq!(
      DltxSourcePath::directory_of("/games/configs/system.ltx"),
      "/games/configs"
    );
    assert_eq!(
      DltxSourcePath::file_name_of("C:/games\\configs/system.ltx"),
      "system.ltx"
    );
  }

  #[test]
  fn names_a_sibling_with_the_separator_the_path_uses() {
    // On Linux an appended backslash would be part of the file name.
    assert_eq!(
      DltxSourcePath::sibling_of("/games/configs/system.ltx", "mod_system_a.ltx"),
      "/games/configs/mod_system_a.ltx"
    );
    assert_eq!(
      DltxSourcePath::sibling_of("configs\\system.ltx", "mod_system_a.ltx"),
      "configs\\mod_system_a.ltx"
    );
  }
}
