use xrf_ltx::Ltx;

use crate::archive_config_ltx::ArchiveConfigLtx;
use crate::patch::config::ArchivePatchConfig;

impl ArchivePatchConfig {
  /// Section listing the logical path prefixes to compare. It is not named `include_folders`, which in the xrCompress
  /// dialect lists directories on disk.
  const SECTION_INCLUDE: &str = "include";

  /// Section listing the logical path prefixes left out of the comparison.
  const SECTION_IGNORE: &str = "ignore";

  /// Applies a parsed LTX configuration, keeping the current value of each absent section.
  pub fn with_ltx(mut self, ltx: &Ltx) -> Self {
    if let Some(extensions) = ArchiveConfigLtx::read_extensions(ltx) {
      self.exclude_extensions = extensions;
    }

    if let Some(prefixes) = ArchiveConfigLtx::read_names(ltx, Self::SECTION_INCLUDE) {
      self.include = prefixes;
    }

    if let Some(prefixes) = ArchiveConfigLtx::read_names(ltx, Self::SECTION_IGNORE) {
      self.ignore = prefixes;
    }

    if let Some(header) = ArchiveConfigLtx::read_header(ltx) {
      self.volume_settings.header = Some(header);
    }

    self
  }
}

impl From<&ArchivePatchConfig> for Ltx {
  /// Writes the comparison scope and header as LTX, which [`ArchivePatchConfig::with_ltx`] reads back unchanged.
  fn from(config: &ArchivePatchConfig) -> Self {
    let mut ltx: Self = Self::new();

    ArchiveConfigLtx::write_extensions(&mut ltx, &config.exclude_extensions);
    ArchiveConfigLtx::write_names(&mut ltx, ArchivePatchConfig::SECTION_INCLUDE, &config.include);
    ArchiveConfigLtx::write_names(&mut ltx, ArchivePatchConfig::SECTION_IGNORE, &config.ignore);
    ArchiveConfigLtx::write_header(&mut ltx, config.volume_settings.header.as_ref());

    ltx
  }
}
