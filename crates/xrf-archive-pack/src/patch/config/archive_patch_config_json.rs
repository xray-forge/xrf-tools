use std::path::Path;

use serde::{Deserialize, Serialize};
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path};
use xrf_ltx::Ltx;

use crate::archive_config_format::ArchiveConfigFormat;
use crate::archive_config_ltx::ArchiveConfigLtx;
use crate::pack::config::ArchivePackHeader;
use crate::patch::config::ArchivePatchConfig;

/// Patching configuration as a file carries it: the comparison scope and the header, without the settings of one run.
///
/// An absent field keeps the value the caller already has.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArchivePatchConfigJson {
  /// Logical path prefixes to compare.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub include: Option<Vec<String>>,
  /// Logical path prefixes left out of the comparison.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub ignore: Option<Vec<String>>,
  /// Extension patterns that leave a file out of the comparison, matched with the dot.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub exclude_extensions: Option<Vec<String>>,
  /// `[header]` entries of the published volumes.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub header: Option<ArchivePackHeader>,
}

impl ArchivePatchConfigJson {
  /// Parses the configuration from JSON text, refusing unknown keys so that a misspelled `ignore` is not lost silently.
  ///
  /// # Errors
  ///
  /// Returns a parse error for malformed JSON, an unknown key, or a value of the wrong shape.
  pub fn parse(source: &[u8]) -> XrfResult<Self> {
    serde_json::from_slice(source).map_serialization_err()
  }

  /// Renders the configuration as JSON text in declaration order, without absent fields and with a trailing newline.
  ///
  /// # Errors
  ///
  /// Returns a serialization error, which these types never produce.
  pub fn render(&self) -> XrfResult<String> {
    let mut rendered: String = serde_json::to_string_pretty(self).map_serialization_err()?;

    rendered.push('\n');

    Ok(rendered)
  }

  fn some_if_populated(values: &[String]) -> Option<Vec<String>> {
    (!values.is_empty()).then(|| values.to_vec())
  }
}

impl From<&ArchivePatchConfig> for ArchivePatchConfigJson {
  /// Copies the fields a file carries, leaving out the settings of one run.
  ///
  /// An empty list is written as absent, so reading the file back keeps the caller's own values.
  fn from(config: &ArchivePatchConfig) -> Self {
    Self {
      include: Self::some_if_populated(&config.include),
      ignore: Self::some_if_populated(&config.ignore),
      exclude_extensions: Self::some_if_populated(&config.exclude_extensions),
      header: config.volume_settings.header.clone(),
    }
  }
}

impl ArchivePatchConfig {
  /// Applies the fields of a parsed JSON configuration, keeping the current value of each absent field.
  #[must_use]
  pub fn with_json(mut self, json: &ArchivePatchConfigJson) -> Self {
    if let Some(prefixes) = &json.include {
      self.include = prefixes.clone();
    }

    if let Some(prefixes) = &json.ignore {
      self.ignore = prefixes.clone();
    }

    if let Some(extensions) = &json.exclude_extensions {
      self.exclude_extensions = extensions.clone();
    }

    if let Some(header) = &json.header {
      self.volume_settings.header = Some(header.clone());
    }

    self
  }

  /// Applies a patching configuration file, in the format its extension names.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an unsupported extension, and a read or parse error for a file that cannot be read in
  /// its format.
  pub fn with_config_file<P: AsRef<Path>>(self, path: P) -> XrfResult<Self> {
    let path: &Path = path.as_ref();

    match ArchiveConfigFormat::of_patch_config(path)? {
      ArchiveConfigFormat::Ltx => Ok(self.with_ltx(&Ltx::read_from_file_standard(path)?)),
      ArchiveConfigFormat::Json => {
        let json: ArchivePatchConfigJson = ArchivePatchConfigJson::parse(&xrf_fs::read(path)?).map_err(|error| {
          XrfError::invalid(format!(
            "Failed to parse patching configuration '{}': {error}",
            format_path(path)
          ))
        })?;

        Ok(self.with_json(&json))
      }
    }
  }

  /// Writes the fields a file carries as a patching configuration, in the format the path's extension names.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an unsupported extension, and an IO error when the file cannot be written.
  pub fn write_config_to_path<P: AsRef<Path>>(&self, path: P) -> XrfResult {
    let path: &Path = path.as_ref();

    let rendered: Vec<u8> = match ArchiveConfigFormat::of_patch_config(path)? {
      ArchiveConfigFormat::Ltx => ArchiveConfigLtx::render(&Ltx::from(self))?,
      ArchiveConfigFormat::Json => ArchivePatchConfigJson::from(self).render()?.into_bytes(),
    };

    StagedFile::write(path, &rendered).map_err(|error| {
      XrfError::io(
        format!(
          "Failed to write the patching configuration to '{}': {error}",
          format_path(path)
        ),
        error.kind(),
      )
    })
  }
}
