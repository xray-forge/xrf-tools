use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};

use crate::pack::config::{ArchivePackConfig, ArchiveVolumeSettings};
use crate::patch::config::ArchivePatchScope;

/// Comparison roots, entry filters, and patch volume settings.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivePatchConfig {
  /// Base of the comparison. An installation mounts in `fsgame.ltx` order, where later declarations win.
  pub input: PathBuf,
  /// Tree the patch delivers, or `None` to compare the archives of [`Self::input`] with its loose files.
  ///
  /// Naming the installation as both sides would find no difference, because its loose files win on both. Naming only
  /// its `db\` directory would miss volumes in subdirectories.
  pub target: Option<PathBuf>,
  pub destination: PathBuf,
  /// Base name of the volumes: `<name>.db` for one, `<name>.db0`, `<name>.db1` and so on for several, with the
  /// configured extension.
  pub name: String,
  /// Logical path prefixes to compare, or everything when empty.
  pub include: Vec<String>,
  /// Logical path prefixes left out, even when [`Self::include`] covers them.
  pub ignore: Vec<String>,
  /// Extension patterns that leave a file out, such as `*.txt`, matched with the dot.
  pub exclude_extensions: Vec<String>,
  /// Settings of the written volumes.
  #[serde(flatten)]
  pub volume_settings: ArchiveVolumeSettings,
}

impl ArchivePatchConfig {
  /// Creates a configuration comparing an installation with its own loose files, published to `destination` under
  /// `name`.
  pub fn new<I: AsRef<Path>, D: AsRef<Path>>(input: I, destination: D, name: &str) -> Self {
    Self {
      input: input.as_ref().into(),
      target: None,
      destination: destination.as_ref().into(),
      name: name.into(),
      include: Vec::new(),
      ignore: Vec::new(),
      exclude_extensions: Vec::new(),
      volume_settings: ArchiveVolumeSettings::default(),
    }
  }

  /// Returns the configuration comparing the input with a separate target tree.
  pub fn with_target<T: AsRef<Path>>(mut self, target: T) -> Self {
    self.target = Some(target.as_ref().into());

    self
  }

  /// Returns whether both sides come from splitting the input.
  pub const fn is_splitting_input(&self) -> bool {
    self.target.is_none()
  }

  /// Returns the pack configuration that publishes the patch. Payloads come from the mounted target, not from its
  /// source path.
  pub(crate) fn to_publication(&self) -> ArchivePackConfig {
    ArchivePackConfig {
      volume_settings: self.volume_settings.clone(),
      ..ArchivePackConfig::new(self.get_target_root(), &self.destination, &self.name)
    }
  }

  /// Returns the root of the target side, which is the input when it is split.
  pub(crate) fn get_target_root(&self) -> &Path {
    self.target.as_deref().unwrap_or(&self.input)
  }

  /// Returns the scope of the comparison.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a prefix that is not a name the engine can address.
  pub(crate) fn to_scope(&self) -> XrfResult<ArchivePatchScope> {
    ArchivePatchScope::new(&self.include, &self.ignore, &self.exclude_extensions)
  }

  /// Checks the configuration before anything is mounted.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an empty input or target path, an invalid prefix, and invalid packing settings.
  pub(crate) fn validate_for_patching(&self) -> XrfResult<()> {
    if self.input.as_os_str().is_empty() {
      return Err(XrfError::invalid(
        "A patch is built against something and no input was given",
      ));
    }

    if self.target.as_ref().is_some_and(|target| target.as_os_str().is_empty()) {
      return Err(XrfError::invalid(
        "A target was named but is empty. Leave it out to compare the input against its own loose tree.",
      ));
    }

    self.to_scope()?;
    self.to_publication().validate_for_packing()
  }
}
