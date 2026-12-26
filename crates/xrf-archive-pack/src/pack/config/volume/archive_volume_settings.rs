use serde::{Deserialize, Serialize};
use xrf_archive::ArchiveVolumeFormat;
use xrf_error::{XrfError, XrfResult};

use crate::pack::config::{ArchivePackHeader, ArchivePackMode, ArchiveVolumeExtension};

/// Settings of the volumes that a pack or a patch writes.
///
/// Both configurations hold it flattened, so its fields appear beside their own in JSON and in the generated types.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveVolumeSettings {
  /// `[header]` written into every volume as chunk 666, or `None` for volumes without one. An `.xrfdb` volume keeps
  /// only its entry point ([`Self::list_unstored_header_keys`]).
  pub header: Option<ArchivePackHeader>,
  pub mode: ArchivePackMode,
  /// Maximum size of a volume file in bytes, counting chunk headers, header text, stored payloads and the descriptor
  /// table. `None` uses the format's own limit ([`Self::get_volume_cap`]).
  ///
  /// Packing refuses a cap it cannot keep, while xrCompress treats its size as a target and often exceeds it.
  pub max_volume_size: Option<u64>,
  /// Whether `max_volume_size` may exceed [`Self::VOLUME_SIZE_MAX`], for an engine fork that raised `XRP_MAX_SIZE`. It
  /// has no effect on `.xrfdb` volumes.
  #[serde(default)]
  pub is_with_oversized_volumes: bool,
  pub volume_extension: ArchiveVolumeExtension,
}

impl ArchiveVolumeSettings {
  /// Largest volume an unmodified engine opens (`XRP_MAX_SIZE` in `xrCompress.h`), and the default cap of `.db`
  /// volumes.
  pub const VOLUME_SIZE_MAX: u64 = 1900 * xrf_units::BYTES_PER_MEGABYTE;

  /// Smallest cap [`Self::with_max_volume_size`] accepts.
  pub const VOLUME_SIZE_MIN: u64 = xrf_units::BYTES_PER_MEGABYTE;

  /// Largest cap of a `.db` volume on any engine, because its data chunk size and entry offsets are 32-bit.
  pub const VOLUME_SIZE_HARD_MAX: u64 = u32::MAX as u64;

  /// Returns the maximum bytes of one volume: the configured size, otherwise [`Self::VOLUME_SIZE_MAX`] for `.db`
  /// volumes and `None` for `.xrfdb` ones.
  pub fn get_volume_cap(&self) -> Option<u64> {
    self.max_volume_size.or(match self.volume_extension.get_format() {
      ArchiveVolumeFormat::Db => Some(Self::VOLUME_SIZE_MAX),
      ArchiveVolumeFormat::Xrfdb => None,
    })
  }

  /// Lists the header keys the volumes will not store, leaving out the default header's entries. It is empty for a
  /// format that stores the whole header.
  pub fn list_unstored_header_keys(&self) -> Vec<&str> {
    match (self.volume_extension.get_format(), &self.header) {
      (ArchiveVolumeFormat::Xrfdb, Some(header)) => header.list_unstored_keys(),
      _ => Vec::new(),
    }
  }

  /// Sets the volume cap, checked against the extension already set.
  ///
  /// # Errors
  ///
  /// Returns an invalid error below [`Self::VOLUME_SIZE_MIN`] and, for `.db` volumes, above [`Self::VOLUME_SIZE_MAX`],
  /// or above [`Self::VOLUME_SIZE_HARD_MAX`] when oversized volumes are allowed.
  pub fn with_max_volume_size(mut self, size: u64) -> XrfResult<Self> {
    self.check_volume_size(size)?;

    self.max_volume_size = Some(size);

    Ok(self)
  }

  /// Allows a cap above [`Self::VOLUME_SIZE_MAX`], which only an engine fork that raised `XRP_MAX_SIZE` can open.
  /// [`Self::VOLUME_SIZE_HARD_MAX`] still applies.
  #[must_use]
  pub fn with_oversized_volumes(mut self, is_allowed: bool) -> Self {
    self.is_with_oversized_volumes = is_allowed;

    self
  }

  /// Refuses a header the engine cannot load, and a cap no set can be written at.
  pub(crate) fn validate(&self) -> XrfResult {
    // Checked here so that a configuration file and a command line flag get the same answer.
    if let Some(header) = &self.header {
      header.require_loadable()?;
    }

    // The minimum is checked only by the setter; a configuration may use any size the engine can mount.
    self
      .max_volume_size
      .map_or(Ok(()), |size| self.check_volume_bounds(size))
  }

  /// Refuses a cap under [`Self::VOLUME_SIZE_MIN`], which is more likely a mistaken unit, or one
  /// [`Self::check_volume_bounds`] refuses.
  fn check_volume_size(&self, size: u64) -> XrfResult {
    if size < Self::VOLUME_SIZE_MIN {
      return Err(XrfError::invalid(format!(
        "Archive volume size must be at least {} bytes, got {size}",
        Self::VOLUME_SIZE_MIN
      )));
    }

    self.check_volume_bounds(size)
  }

  /// Refuses a cap of zero and, for `.db` volumes, one above [`Self::VOLUME_SIZE_HARD_MAX`], or above
  /// [`Self::VOLUME_SIZE_MAX`] unless oversized volumes are allowed.
  fn check_volume_bounds(&self, size: u64) -> XrfResult {
    if size == 0 {
      return Err(XrfError::invalid("Archive volume size must be greater than zero"));
    }

    if self.volume_extension.get_format() == ArchiveVolumeFormat::Xrfdb {
      return Ok(());
    }

    if size > Self::VOLUME_SIZE_HARD_MAX {
      return Err(XrfError::invalid(format!(
        "Archive volume size must not exceed {} bytes, the most a volume's 32-bit sizes and offsets declare, got \
         {size}. Nothing lifts this bound; check the number for a stray digit.",
        Self::VOLUME_SIZE_HARD_MAX
      )));
    }

    if size > Self::VOLUME_SIZE_MAX && !self.is_with_oversized_volumes {
      return Err(XrfError::invalid(format!(
        "Archive volume size must not exceed {} bytes, got {size}. No unmodified engine mounts a larger volume; allow \
         oversized volumes to pack one anyway.",
        Self::VOLUME_SIZE_MAX
      )));
    }

    Ok(())
  }
}

impl Default for ArchiveVolumeSettings {
  /// Returns the settings of an ordinary `gamedata` set: the default header, compression, and the format's own size
  /// limit.
  fn default() -> Self {
    Self {
      header: Some(ArchivePackHeader::default()),
      mode: ArchivePackMode::default(),
      max_volume_size: None,
      is_with_oversized_volumes: false,
      volume_extension: ArchiveVolumeExtension::default(),
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfError;

  use super::ArchiveVolumeSettings;
  use crate::pack::config::{ArchivePackHeader, ArchivePackHeaderEntry, ArchivePackMode, ArchiveVolumeExtension};

  #[test]
  fn defaults_match_the_engine() {
    let settings: ArchiveVolumeSettings = ArchiveVolumeSettings::default();

    assert_eq!(settings.header, Some(ArchivePackHeader::default()));
    assert_eq!(settings.mode, ArchivePackMode::Compress);
    assert_eq!(settings.get_volume_cap(), Some(ArchiveVolumeSettings::VOLUME_SIZE_MAX));
    assert_eq!(settings.volume_extension, ArchiveVolumeExtension::Db);
    assert!(settings.validate().is_ok(), "the defaults are themselves writable");
  }

  #[test]
  fn packs_an_oversized_volume_only_when_that_is_asked_for_explicitly() {
    let oversized: u64 = ArchiveVolumeSettings::VOLUME_SIZE_MAX + 1;

    let settings: ArchiveVolumeSettings = ArchiveVolumeSettings::default()
      .with_oversized_volumes(true)
      .with_max_volume_size(oversized)
      .expect("an allowed oversized size is taken as given");

    assert_eq!(settings.get_volume_cap(), Some(oversized));
    assert!(settings.validate().is_ok(), "the gate honours the same flag");

    // The size is checked when it is set, so allowing oversized volumes afterwards is too late.
    let error: XrfError = ArchiveVolumeSettings::default()
      .with_max_volume_size(oversized)
      .expect_err("the bound still stands until it is lifted");

    assert!(error.to_string().contains("oversized volumes"), "{error}");

    assert!(
      ArchiveVolumeSettings::default()
        .with_oversized_volumes(true)
        .with_max_volume_size(ArchiveVolumeSettings::VOLUME_SIZE_MIN - 1)
        .is_err()
    );
  }

  #[test]
  fn keeps_the_typo_guard_above_everything_the_fork_flag_lifts() {
    let mistyped: u64 = ArchiveVolumeSettings::VOLUME_SIZE_HARD_MAX + 1;
    let error: XrfError = ArchiveVolumeSettings::default()
      .with_oversized_volumes(true)
      .with_max_volume_size(mistyped)
      .expect_err("the hard bound is not the one the flag lifts");

    assert!(error.to_string().contains("stray digit"), "{error}");

    // The field can be set directly, so validation checks it again.
    let mut settings: ArchiveVolumeSettings = ArchiveVolumeSettings::default().with_oversized_volumes(true);

    settings.max_volume_size = Some(mistyped);

    assert!(settings.validate().is_err());

    settings.max_volume_size = Some(ArchiveVolumeSettings::VOLUME_SIZE_HARD_MAX);

    assert!(settings.validate().is_ok());
  }

  #[test]
  fn refuses_an_oversized_volume_its_32_bit_fields_cannot_declare() {
    let past_the_fields: u64 = u64::from(u32::MAX) + 1;

    assert!(
      ArchiveVolumeSettings::default()
        .with_oversized_volumes(true)
        .with_max_volume_size(past_the_fields)
        .is_err()
    );
  }

  #[test]
  fn refuses_a_volume_size_outside_the_range_the_engine_mounts() {
    let (min, max): (u64, u64) = (
      ArchiveVolumeSettings::VOLUME_SIZE_MIN,
      ArchiveVolumeSettings::VOLUME_SIZE_MAX,
    );

    for size in [min, max, min + 1] {
      let settings: ArchiveVolumeSettings = ArchiveVolumeSettings::default()
        .with_max_volume_size(size)
        .expect("a size within range is taken as given");

      assert_eq!(settings.max_volume_size, Some(size));
    }

    for size in [0, 1, min - 1, max + 1, max * 4] {
      assert!(
        ArchiveVolumeSettings::default().with_max_volume_size(size).is_err(),
        "{size} bytes is refused rather than clamped"
      );
    }
  }

  #[test]
  fn an_xrfdb_volume_has_no_cap_but_the_one_asked_for() {
    let settings: ArchiveVolumeSettings = ArchiveVolumeSettings {
      volume_extension: ArchiveVolumeExtension::Xrfdb,
      ..ArchiveVolumeSettings::default()
    };
    let past_the_engine: u64 = ArchiveVolumeSettings::VOLUME_SIZE_HARD_MAX * 2;

    assert_eq!(settings.get_volume_cap(), None);

    let capped: ArchiveVolumeSettings = settings
      .clone()
      .with_max_volume_size(past_the_engine)
      .expect("the engine's limit is not this format's");

    assert_eq!(capped.get_volume_cap(), Some(past_the_engine));
    assert!(capped.validate().is_ok());
    assert!(
      settings
        .with_max_volume_size(ArchiveVolumeSettings::VOLUME_SIZE_MIN - 1)
        .is_err(),
      "a unit mistaken is as likely here"
    );
  }

  #[test]
  fn only_an_xrfdb_set_leaves_header_keys_out() {
    let mut settings: ArchiveVolumeSettings = ArchiveVolumeSettings {
      header: Some(ArchivePackHeader::default().with_overrides(&[
        ArchivePackHeaderEntry::new("entry_point", "$fs_root$\\levels\\"),
        ArchivePackHeaderEntry::new("level_ver", "1.0"),
      ])),
      ..ArchiveVolumeSettings::default()
    };

    assert!(settings.list_unstored_header_keys().is_empty());

    settings.volume_extension = ArchiveVolumeExtension::Xrfdb;

    assert_eq!(settings.list_unstored_header_keys(), ["level_ver"]);
  }
}
