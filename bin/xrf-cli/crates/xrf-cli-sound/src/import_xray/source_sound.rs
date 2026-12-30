use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_sound_xray_import::{ImportedSound, XraySoundImport};

/// Sound of an X-Ray tree to import.
pub(crate) struct SourceSound {
  /// Name of the sound in rules.
  pub(crate) name: String,
  pub(crate) file: PathBuf,
  /// Either `.ogg` or `.wav`.
  pub(crate) extension: XrayExtension,
  /// The `.thm` beside a `.wav`.
  pub(crate) thumbnail: Option<PathBuf>,
}

impl SourceSound {
  /// Returns the place that the sound is written to, below the destination.
  pub(crate) fn format_place(&self) -> String {
    format!("sounds/{}.{}", self.name.replace('\\', "/"), self.extension)
  }

  /// Reads the sound's settings, its own `bytes` or its thumbnail holding them.
  ///
  /// # Errors
  ///
  /// Returns an error when the thumbnail cannot be read, or the importer refuses the settings.
  pub(crate) fn import(&self, bytes: &[u8]) -> XrfResult<ImportedSound> {
    if self.extension == XrayExtension::Ogg {
      return XraySoundImport::read_ogg(bytes);
    }

    XraySoundImport::read_wave(
      self
        .thumbnail
        .as_ref()
        .map(|it| xrf_fs::read_file(it, "Sound thumbnail was not read"))
        .transpose()?,
    )
  }
}
