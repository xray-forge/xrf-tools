use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_ltx::{Ltx, LtxResolution, Section};
use xrf_report::Severity;

use crate::issue::config_issue::ConfigIssue;
use crate::issue::config_issues::ConfigIssues;
use crate::read::config_reader::ConfigReader;

/// Config of the game, resolved in its tree's dialect (includes, inheritance, mod overrides), or plain text such as
/// custom data. Clones share the content.
#[derive(Clone, Debug)]
pub struct ConfigFile {
  /// Path under `configs`, or the origin of the text, as issues name it.
  path: String,
  resolution: Arc<LtxResolution>,
}

impl ConfigFile {
  /// Creates the config at `path` from `resolution`.
  pub fn of_resolution(path: &str, resolution: Arc<LtxResolution>) -> Self {
    Self {
      path: String::from(path),
      resolution,
    }
  }

  /// Parses `text` as config `path` without resolving it.
  ///
  /// # Errors
  ///
  /// Returns an error when `text` is not valid LTX.
  pub fn parse(path: &str, text: &str) -> XrfResult<Self> {
    Ok(Self::of_resolution(
      path,
      Arc::new(LtxResolution::new_plain(Ltx::read_from_str(text)?)),
    ))
  }

  pub fn get_path(&self) -> &str {
    &self.path
  }

  pub fn has_section(&self, name: &str) -> bool {
    self.get_ltx().section(name).is_some()
  }

  /// Returns section names in file order.
  pub fn get_section_names(&self) -> impl Iterator<Item = &str> {
    self.get_ltx().iter().map(|(name, _)| name)
  }

  /// Returns a reader of section `name` that adds to `issues`, or `None` when it is missing, which is not an issue.
  pub fn read_section<'f, 'i>(&'f self, name: &'f str, issues: &'i mut ConfigIssues) -> Option<ConfigReader<'f, 'i>> {
    let section: &Section = self.get_ltx().section(name)?;

    Some(ConfigReader::new(&self.path, name, section, issues))
  }

  /// Returns a reader of a required section, or `None` with an issue when it is missing.
  pub fn require_section<'f, 'i>(
    &'f self,
    name: &'f str,
    issues: &'i mut ConfigIssues,
  ) -> Option<ConfigReader<'f, 'i>> {
    if !self.has_section(name) {
      issues.push(ConfigIssue {
        file: self.path.clone(),
        section: Some(String::from(name)),
        key: None,
        message: String::from("is missing"),
        severity: Severity::Failure,
      });

      return None;
    }

    self.read_section(name, issues)
  }

  /// Returns the resolved `Ltx`, for readers that take one.
  pub fn get_ltx(&self) -> &Ltx {
    &self.resolution.ltx
  }
}
