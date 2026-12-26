use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path};
use xrf_ltx::Ltx;

use crate::archive_config_format::ArchiveConfigFormat;
use crate::archive_config_ltx::ArchiveConfigLtx;
use crate::pack::config::{ArchivePackConfig, ArchivePackConfigJson};

impl ArchivePackConfig {
  /// Applies a packing configuration file, in the format its extension names.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an unsupported extension, and a read or parse error for a file that cannot be read in
  /// its format.
  pub fn with_config_file<P: AsRef<Path>>(self, path: P) -> XrfResult<Self> {
    let path: &Path = path.as_ref();

    match ArchiveConfigFormat::of_pack_config(path)? {
      ArchiveConfigFormat::Ltx => Ok(self.with_ltx(&Ltx::read_from_file_standard(path)?)),
      ArchiveConfigFormat::Json => {
        let json: ArchivePackConfigJson = ArchivePackConfigJson::parse(&xrf_fs::read(path)?).map_err(|error| {
          XrfError::invalid(format!(
            "Failed to parse packing configuration '{}': {error}",
            format_path(path)
          ))
        })?;

        Ok(self.with_json(&json))
      }
    }
  }

  /// Writes the fields a file carries as a packing configuration, in the format the path's extension names.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an unsupported extension, and an IO error when the file cannot be written.
  pub fn write_config_to_path<P: AsRef<Path>>(&self, path: P) -> XrfResult {
    let path: &Path = path.as_ref();

    let rendered: Vec<u8> = match ArchiveConfigFormat::of_pack_config(path)? {
      ArchiveConfigFormat::Ltx => ArchiveConfigLtx::render(&Ltx::from(self))?,
      ArchiveConfigFormat::Json => ArchivePackConfigJson::from(self).render()?.into_bytes(),
    };

    StagedFile::write(path, &rendered).map_err(|error| {
      XrfError::io(
        format!(
          "Failed to write the packing configuration to '{}': {error}",
          format_path(path)
        ),
        error.kind(),
      )
    })
  }
}
