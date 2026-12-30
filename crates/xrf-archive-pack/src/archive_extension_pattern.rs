use xrf_text::Wildcard;

/// Matches the `[options] exclude_exts` patterns of a packing or patching configuration.
///
/// A pattern is matched, without case, against the extension of a name's last component with its dot. It takes the `*`
/// and `?` wildcards of xrCompress's `PatternMatch`.
pub(crate) struct ArchiveExtensionPattern;

impl ArchiveExtensionPattern {
  /// Returns whether any of `patterns` matches the extension of `name`.
  pub(crate) fn is_any_matched(name: &str, patterns: &[String]) -> bool {
    if patterns.is_empty() {
      return false;
    }

    let extension: String = Self::extension_of(&name.to_ascii_lowercase()).to_owned();

    patterns.iter().any(|pattern| Self::matches(&extension, pattern))
  }

  /// Returns the extension of a name's last component with its dot, or an empty string when it has none.
  pub(crate) fn extension_of(name: &str) -> &str {
    let file: &str = name.rsplit(['\\', '/']).next().unwrap_or(name);

    file.rfind('.').map_or("", |dot| &file[dot..])
  }

  /// Returns whether `text` matches a `*` and `?` wildcard pattern without case, as `PatternMatch` decides.
  pub(crate) fn matches(text: &str, pattern: &str) -> bool {
    Wildcard::matches(text.to_ascii_lowercase(), pattern.to_ascii_lowercase())
  }
}

#[cfg(test)]
mod tests {
  use super::ArchiveExtensionPattern;

  fn patterns(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| String::from(*value)).collect()
  }

  #[test]
  fn matches_wildcards_case_insensitively() {
    assert!(ArchiveExtensionPattern::matches(".txt", "*.txt"));
    assert!(ArchiveExtensionPattern::matches(".TXT", "*.txt"));
    assert!(ArchiveExtensionPattern::matches(".json", "*.js?n"));
    assert!(ArchiveExtensionPattern::matches(".anything", "*"));
    assert!(!ArchiveExtensionPattern::matches(".ltx", "*.txt"));
    assert!(!ArchiveExtensionPattern::matches("", "*.txt"));
  }

  #[test]
  fn an_extension_is_the_last_components_with_its_dot() {
    assert_eq!(ArchiveExtensionPattern::extension_of("configs\\system.ltx"), ".ltx");
    assert_eq!(ArchiveExtensionPattern::extension_of("archive.tar.gz"), ".gz");
    assert_eq!(
      ArchiveExtensionPattern::extension_of("configs.d\\readme"),
      "",
      "a dotted directory is not it"
    );
    assert_eq!(ArchiveExtensionPattern::extension_of("configs\\system."), ".");
  }

  #[test]
  fn a_name_is_matched_by_its_extension_alone() {
    // A pattern reaches only the extension, so one naming more of the name matches nothing.
    assert!(ArchiveExtensionPattern::is_any_matched(
      "Configs\\Data.JSON",
      &patterns(&["*.js?n"])
    ));
    assert!(!ArchiveExtensionPattern::is_any_matched(
      "archive.tar.gz",
      &patterns(&["*.tar.gz"])
    ));
    assert!(!ArchiveExtensionPattern::is_any_matched("configs\\system.ltx", &[]));
  }
}
