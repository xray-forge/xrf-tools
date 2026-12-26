use serde::{Deserialize, Serialize};
use xrf_error::{MapXrfErr, XrfResult};

use crate::pack::config::{ArchivePackConfig, ArchivePackDirectory, ArchivePackHeader};

/// Packing configuration as a JSON file carries it, without the settings of one run.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArchivePackConfigJson {
  /// Extension patterns from `[options] exclude_exts`, matched against the extension with its dot.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub exclude_extensions: Option<Vec<String>>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub include_files: Option<Vec<String>>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub include_directories: Option<Vec<ArchivePackDirectory>>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub exclude_directories: Option<Vec<ArchivePackDirectory>>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub header: Option<ArchivePackHeader>,
}

impl ArchivePackConfigJson {
  /// Parses the configuration from JSON text.
  ///
  /// # Errors
  ///
  /// Returns a parse error for malformed JSON, an unknown key, or a value of the wrong shape.
  pub fn parse(source: &[u8]) -> XrfResult<Self> {
    serde_json::from_slice(source).map_serialization_err()
  }

  /// Renders the configuration as JSON text.
  ///
  /// # Errors
  ///
  /// Returns a serialization error, which these types never produce.
  pub fn render(&self) -> XrfResult<String> {
    let mut rendered: String = serde_json::to_string_pretty(self).map_serialization_err()?;

    rendered.push('\n');

    Ok(rendered)
  }

  fn some_if_populated<T: Clone>(values: &[T]) -> Option<Vec<T>> {
    (!values.is_empty()).then(|| values.to_vec())
  }
}

impl From<&ArchivePackConfig> for ArchivePackConfigJson {
  /// Copies the fields a file carries, leaving out the settings of one run.
  fn from(config: &ArchivePackConfig) -> Self {
    Self {
      exclude_extensions: Self::some_if_populated(&config.exclude_extensions),
      include_files: Self::some_if_populated(&config.include_files),
      include_directories: Self::some_if_populated(&config.include_directories),
      exclude_directories: Self::some_if_populated(&config.exclude_directories),
      header: config.volume_settings.header.clone(),
    }
  }
}

impl ArchivePackConfig {
  /// Applies the fields of a parsed JSON configuration, keeping the current value of each absent field.
  pub fn with_json(mut self, json: &ArchivePackConfigJson) -> Self {
    if let Some(extensions) = &json.exclude_extensions {
      self.exclude_extensions = extensions.clone();
    }

    if let Some(files) = &json.include_files {
      self.include_files = files.clone();
    }

    if let Some(directories) = &json.include_directories {
      self.include_directories = directories.clone();
    }

    if let Some(directories) = &json.exclude_directories {
      self.exclude_directories = directories.clone();
    }

    if let Some(header) = &json.header {
      self.volume_settings.header = Some(header.clone());
    }

    self
  }
}
