use serde::{Deserialize, Serialize};
use xrf_archive::ArchiveVolumeFormat;
use xrf_error::{XrfError, XrfResult};

use crate::pack::config::{ArchivePackHeader, ArchivePackMode, ArchiveVolumeExtension};

/// How a set of archive volumes is written, whatever chose what goes in it: the header every volume carries, how
/// payloads are stored, how large a volume may grow, and the extension the volumes take.
///
/// A packing and a patching configuration both publish volumes and hold one of these each, flattened, so the wire and
/// the generated types name these fields beside the configuration's own.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveVolumeSettings {
  /// `[header]` written into every volume as chunk 666, or none for volumes without one. An `.xrfdb` volume keeps only
  /// where it mounts ([`Self::list_unstored_header_keys`]).
  pub header: Option<ArchivePackHeader>,
  pub mode: ArchivePackMode,
  /// Hard maximum for a produced volume file, counting every byte it holds: chunk headers, header text, payloads as
  /// they are actually stored, and the descriptor table written last. Packing refuses a cap it cannot keep rather
  /// than exceeding it, which is stricter than the target xrCompress tests before each file and routinely overshoots.
  /// None leaves it to the format ([`Self::get_volume_cap`]).
  pub max_volume_size: Option<u64>,
  /// Let `max_volume_size` exceed [`Self::VOLUME_SIZE_MAX`], for an engine fork that raised `XRP_MAX_SIZE`. It says
  /// nothing of `.xrfdb` volumes, which that limit does not hold for.
  #[serde(default)]
  pub is_with_oversized_volumes: bool,
  pub volume_extension: ArchiveVolumeExtension,
}

impl ArchiveVolumeSettings {
  /// Largest volume the engine will open, and the default for what it opens (`XRP_MAX_SIZE` in `xrCompress.h`).
  pub const VOLUME_SIZE_MAX: u64 = 1900 * xrf_units::BYTES_PER_MEGABYTE;

  /// Smallest volume size a caller may ask for.
  pub const VOLUME_SIZE_MIN: u64 = xrf_units::BYTES_PER_MEGABYTE;

  /// Ceiling no `.db` configuration may pass, whatever it allows: a volume declares its data chunk's size and every
  /// entry's offset in 32 bits, so no engine fork mounts a larger one.
  pub const VOLUME_SIZE_HARD_MAX: u64 = u32::MAX as u64;

  /// The most bytes a volume of this set may take, or `None` where nothing limits it: the size asked for, otherwise
  /// what an unmodified engine opens. Only `.xrfdb` volumes, which no engine limit holds for, go without one.
  pub fn get_volume_cap(&self) -> Option<u64> {
    self.max_volume_size.or(match self.volume_extension.get_format() {
      ArchiveVolumeFormat::Db => Some(Self::VOLUME_SIZE_MAX),
      ArchiveVolumeFormat::Xrfdb => None,
    })
  }

  /// Keys of the header that its volumes will not hold, the default header's aside. None for a format that stores the
  /// header whole.
  pub fn list_unstored_header_keys(&self) -> Vec<&str> {
    match (self.volume_extension.get_format(), &self.header) {
      (ArchiveVolumeFormat::Xrfdb, Some(header)) => header.list_unstored_keys(),
      _ => Vec::new(),
    }
  }

  /// Take an explicit volume size for the extension already set, refusing one outside the range the engine can mount.
  ///
  /// # Errors
  ///
  /// Returns an invalid error below [`Self::VOLUME_SIZE_MIN`], or above [`Self::VOLUME_SIZE_MAX`] unless oversized
  /// volumes are allowed. Only the first holds for `.xrfdb` volumes.
  pub fn with_max_volume_size(mut self, size: u64) -> XrfResult<Self> {
    self.check_volume_size(size)?;

    self.max_volume_size = Some(size);

    Ok(self)
  }

  /// Allow a volume size past [`Self::VOLUME_SIZE_MAX`], which only an engine fork that raised `XRP_MAX_SIZE` can
  /// open.
  ///
  /// [`Self::VOLUME_SIZE_HARD_MAX`] still stands: this lifts an engine limit, not the guard against a mistyped number.
  #[must_use]
  pub fn with_oversized_volumes(mut self, is_allowed: bool) -> Self {
    self.is_with_oversized_volumes = is_allowed;

    self
  }

  /// Reject settings that cannot produce engine-mountable volumes: a header the engine cannot load, or a volume size
  /// no set can be written at.
  pub(crate) fn validate(&self) -> XrfResult {
    // A header is optional; one that exists and cannot be loaded is not. Judged here rather than at each surface, so
    // a configuration file reaches the same answer a flag does.
    if let Some(header) = &self.header {
      header.require_loadable()?;
    }

    // The minimum is a guard on what a person types, kept by the setters; a configuration packs at any size the
    // engine can mount.
    self
      .max_volume_size
      .map_or(Ok(()), |size| self.check_volume_bounds(size))
  }

  /// Refuses a volume size a person asks for outside the range the engine can mount: under
  /// [`Self::VOLUME_SIZE_MIN`], which is more likely a unit mistaken than a set meant to hold a few kilobytes a volume,
  /// or past what [`Self::check_volume_bounds`] refuses.
  fn check_volume_size(&self, size: u64) -> XrfResult {
    if size < Self::VOLUME_SIZE_MIN {
      return Err(XrfError::invalid(format!(
        "Archive volume size must be at least {} bytes, got {size}",
        Self::VOLUME_SIZE_MIN
      )));
    }

    self.check_volume_bounds(size)
  }

  /// Refuses a volume size no set can be packed at: none, past [`Self::VOLUME_SIZE_MAX`] unless oversized volumes are
  /// allowed, and past [`Self::VOLUME_SIZE_HARD_MAX`] ever. An `.xrfdb` volume may be of any size but none.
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
  /// What the engine expects of a `gamedata` set: the mountable header, compressed where it compresses, and volumes as
  /// large as their format allows.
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

    // The escape hatch is applied first, and the size it lifts the bound for is then taken as given.
    let settings: ArchiveVolumeSettings = ArchiveVolumeSettings::default()
      .with_oversized_volumes(true)
      .with_max_volume_size(oversized)
      .expect("an allowed oversized size is taken as given");

    assert_eq!(settings.get_volume_cap(), Some(oversized));
    assert!(settings.validate().is_ok(), "the gate honours the same flag");

    // The other order refuses, and says what would have allowed it.
    let error: XrfError = ArchiveVolumeSettings::default()
      .with_max_volume_size(oversized)
      .expect_err("the bound still stands until it is lifted");

    assert!(error.to_string().contains("oversized volumes"), "{error}");

    // Lifting the bound is not lifting the floor: only the maximum is a fork's business.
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

    // Nor can the field be set past it directly: the gate before any write says the same thing.
    let mut settings: ArchiveVolumeSettings = ArchiveVolumeSettings::default().with_oversized_volumes(true);

    settings.max_volume_size = Some(mistyped);

    assert!(settings.validate().is_err());

    // The bound itself is allowed, so the refusal is a ceiling rather than an off-by-one.
    settings.max_volume_size = Some(ArchiveVolumeSettings::VOLUME_SIZE_HARD_MAX);

    assert!(settings.validate().is_ok());
  }

  // A volume declares its data chunk's size and every entry's offset in 32 bits, so no fork mounts one past them.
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

    // Neither bound is clamped: an accepted size is the size that was asked for.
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
