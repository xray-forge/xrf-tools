use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XrayLogicalPath;

use crate::archive_extension_pattern::ArchiveExtensionPattern;

/// Entries a comparison may look at.
#[derive(Debug, Default)]
pub(crate) struct ArchivePatchScope {
  include: Vec<String>,
  ignore: Vec<String>,
  /// Extension patterns as authored, matched as in a packing configuration.
  extensions: Vec<String>,
}

impl ArchivePatchScope {
  /// Creates a scope from authored prefixes, folded to engine names, and extension patterns kept as written.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a prefix that is not a name the engine can address.
  pub(crate) fn new(include: &[String], ignore: &[String], extensions: &[String]) -> XrfResult<Self> {
    Ok(Self {
      include: Self::fold_prefixes(include)?,
      ignore: Self::fold_prefixes(ignore)?,
      extensions: extensions.to_vec(),
    })
  }

  /// Returns whether an engine name is in scope. An empty include list covers everything, and an ignored prefix wins
  /// over an included one.
  pub(crate) fn admits(&self, name: &str) -> bool {
    if !self.include.is_empty() && !self.matches_any(&self.include, name) {
      return false;
    }

    if self.matches_any(&self.ignore, name) {
      return false;
    }

    !ArchiveExtensionPattern::is_any_matched(name, &self.extensions)
  }

  /// Returns whether the scope names any prefix to include.
  pub(crate) fn is_narrowed(&self) -> bool {
    !self.include.is_empty()
  }

  fn matches_any(&self, prefixes: &[String], name: &str) -> bool {
    prefixes
      .iter()
      .any(|prefix| XrayLogicalPath::is_component_prefix(name, prefix))
  }

  fn fold_prefixes(prefixes: &[String]) -> XrfResult<Vec<String>> {
    prefixes
      .iter()
      .map(|prefix| {
        XrayLogicalPath::normalize(prefix).map_err(|error| {
          XrfError::invalid(format!(
            "Patch scope '{prefix}' is not a name the engine can address: {error}"
          ))
        })
      })
      .collect()
  }
}
