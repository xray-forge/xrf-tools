use xrf_error::XrfResult;

use crate::export_blender_template::stored_zip::StoredZip;

/// Application template of Blender for the models, as the archive that Blender installs one from.
pub(crate) struct BlenderTemplate;

impl BlenderTemplate {
  const SCRIPT: &'static str = include_str!("../../blender/XRF/__init__.py");
  /// Its directory is the name that File > New shows.
  const SCRIPT_NAME: &'static str = "XRF/__init__.py";

  /// Writes the archive.
  ///
  /// # Errors
  ///
  /// Returns an error when the script has no place in an archive.
  pub(crate) fn render() -> XrfResult<Vec<u8>> {
    StoredZip::render(Self::SCRIPT_NAME, Self::SCRIPT.as_bytes())
  }
}
