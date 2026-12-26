use std::borrow::Cow;
use std::path::{Path, PathBuf};

use xrf_archive::{ArchiveDataRoot, ArchiveDescriptor, ArchiveProject, ArchiveVolumeFormat};
use xrf_error::XrfResult;
use xrf_fs::format_path;

use crate::mount::plan::VolumeScan;
use crate::mount::{FsgameFile, XrayPlannedMount, XrayRootProbe};
use crate::path::{normalize, normalize_base};
use crate::source::XraySourceKind;

/// Ordered sources to mount for one search path, highest priority first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct XrayMountPlan {
  mounts: Vec<XrayPlannedMount>,
  /// Gamedata location of the installation, or the default for any other path.
  data_root: ArchiveDataRoot,
}

impl XrayMountPlan {
  /// Creates an empty mount plan.
  pub(crate) fn new() -> Self {
    Self::default()
  }

  /// Plans one directory as a complete loose root.
  pub(crate) fn root(path: impl AsRef<Path>) -> XrfResult<Self> {
    Self::new().with(path, "", "root")
  }

  /// Plans the loose root an asset sits in, or an empty plan when none is found.
  pub(crate) fn implied(asset: impl AsRef<Path>) -> XrfResult<Self> {
    match XrayRootProbe::implied_root(asset) {
      Some(root) => Self::new().with(root, "", "implied"),
      None => Ok(Self::new()),
    }
  }

  /// Plans the nearest installation containing an asset, or an empty plan when there is none.
  ///
  /// # Errors
  ///
  /// Returns an error when the fsgame file of the installation cannot be read, decoded, or parsed, or as
  /// [`Self::from_fsgame_file`] does.
  pub(crate) fn implied_install(asset: impl AsRef<Path>) -> XrfResult<Self> {
    match XrayRootProbe::implied_installation(asset.as_ref()) {
      Some(install) => Self::from_fsgame(install),
      None => Ok(Self::new()),
    }
  }

  /// Plans one volume, or the volumes directly in a directory, as one archive source.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the directory holds volumes of two formats.
  pub(crate) fn volumes(path: impl AsRef<Path>) -> XrfResult<Self> {
    Self::new()
      .with_kind(path, "", "volumes", XraySourceKind::Archive)?
      .ensure_single_format()
  }

  /// Plans every volume beneath a path, one archive mount each, highest priority first.
  ///
  /// # Errors
  ///
  /// Returns an error when the path cannot be walked, and an invalid error when the volumes are of two formats.
  pub(crate) fn nested_volumes(path: impl AsRef<Path>) -> XrfResult<Self> {
    Self::new()
      .with_volumes(ArchiveProject::discover_volumes(path)?, "volumes")?
      .ensure_single_format()
  }

  /// Appends one archive mount per volume, highest priority first; `volumes` is in merge order.
  fn with_volumes(self, volumes: Vec<PathBuf>, origin: &str) -> XrfResult<Self> {
    let mut plan: Self = self;

    for volume in volumes.into_iter().rev() {
      plan = plan.with_kind(volume, "", origin, XraySourceKind::Archive)?;
    }

    Ok(plan)
  }

  /// Plans a whole installation from its fsgame file.
  ///
  /// # Errors
  ///
  /// Returns an error when the fsgame file is missing or cannot be read, decoded, or parsed, or as
  /// [`Self::from_fsgame_file`] does.
  pub(crate) fn from_fsgame(install: impl AsRef<Path>) -> XrfResult<Self> {
    Self::from_fsgame_file(&FsgameFile::read(install)?)
  }

  /// Plans the mounts of a parsed fsgame file from the directories that exist now.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the declared directories hold volumes of two formats between them.
  pub(crate) fn from_fsgame_file(fsgame: &FsgameFile) -> XrfResult<Self> {
    let mut plan: Self = Self {
      data_root: fsgame.find_data_root(),
      ..Self::new()
    };

    // Reversed, because the last declaration wins and must be searched first.
    for declaration in fsgame.get_declarations().iter().rev() {
      let Some(path) = fsgame.resolve(&declaration.alias) else {
        continue;
      };

      if !path.is_dir() {
        continue;
      }

      // Declared gamedata is planned even when empty: archive-only installations write overrides there.
      if Self::is_gamedata_root(fsgame, &path) {
        plan = plan.with_kind(path, "", &declaration.alias, XraySourceKind::Directory)?;

        continue;
      }

      // The engine's `Recurse` archives any volume it descends onto (`ProcessOne`), so a recursive alias also reaches
      // volumes in subdirectories, while a non-recursive one stops at its own directory.
      //
      // A recursive alias inside gamedata is searched only when it holds volumes directly. The gamedata mount already
      // reads its loose files, and walking every such subtree would cost a full gamedata walk on every mount.
      // todo: Mount volumes a recursive alias inside gamedata reaches only in its subdirectories, which the engine
      //  archives too.
      let scan: VolumeScan = Self::scan_volumes(&path);

      match scan {
        // Planned as one archive despite the failed listing, so that opening it fails and the source is reported as
        // skipped. Walking it for volumes instead would fail the same way and cost the rest of the installation.
        VolumeScan::Unreadable => {
          plan = plan.with_kind(path, "", &declaration.alias, XraySourceKind::Archive)?;
        }
        _ if declaration.is_recursive && (scan == VolumeScan::Present || !Self::is_inside_gamedata(fsgame, &path)) => {
          plan = match ArchiveProject::discover_volumes(&path) {
            Ok(volumes) => plan.with_volumes(volumes, &declaration.alias)?,
            // A subtree that cannot be walked is planned the same way, so it is reported as skipped and the rest of the
            // installation still mounts.
            Err(error) if scan == VolumeScan::Absent => {
              log::warn!("Cannot walk declared directory {}: {error}", format_path(&path));

              plan.with_kind(path, "", &declaration.alias, XraySourceKind::Archive)?
            }
            Err(error) => return Err(error),
          };
        }
        VolumeScan::Present => {
          plan = plan.with_kind(path, "", &declaration.alias, XraySourceKind::Archive)?;
        }
        // Normal for fsgame: most aliases resolve inside gamedata or name writable state, so reporting them would make
        // every healthy installation look incomplete.
        VolumeScan::Absent => {}
      }
    }

    plan.ensure_single_format()
  }

  /// Refuses a plan whose archive mounts hold volumes of two formats. Checked while planning, because a mount that
  /// fails later is only skipped, and half an installation would still be read.
  fn ensure_single_format(self) -> XrfResult<Self> {
    let volumes: Vec<PathBuf> = self
      .mounts
      .iter()
      .filter(|mount| mount.kind == XraySourceKind::Archive)
      .flat_map(|mount| Self::list_volumes(&mount.path))
      .collect();

    ArchiveVolumeFormat::ensure_single(volumes.iter().map(PathBuf::as_path))?;

    Ok(self)
  }

  /// Lists the volumes an archive mount at `path` opens: that volume, or those directly in that directory. A directory
  /// that cannot be listed gives none; opening it reports the failure.
  fn list_volumes(path: &Path) -> Vec<PathBuf> {
    if path.is_file() {
      return vec![path.to_path_buf()];
    }

    let mut volumes: Vec<PathBuf> = xrf_fs::read_dir(path)
      .into_iter()
      .flat_map(Iterator::flatten)
      .map(|entry| entry.path())
      .filter(|path| Self::is_volume(path))
      .collect();

    volumes.sort();

    volumes
  }

  /// Appends a directory mount.
  ///
  /// # Errors
  ///
  /// Returns an error when `base` is not a valid X-Ray logical path.
  pub(crate) fn with(self, path: impl AsRef<Path>, base: &str, origin: &str) -> XrfResult<Self> {
    self.with_kind(path, base, origin, XraySourceKind::Directory)
  }

  /// Appends a mount of the requested source kind.
  ///
  /// # Errors
  ///
  /// Returns an error when `base` is not a valid X-Ray logical path.
  pub(crate) fn with_kind(
    mut self,
    path: impl AsRef<Path>,
    base: &str,
    origin: &str,
    kind: XraySourceKind,
  ) -> XrfResult<Self> {
    self.mounts.push(XrayPlannedMount {
      path: path.as_ref().to_path_buf(),
      base: normalize_base(base)?,
      kind,
      origin: origin.to_string(),
      ignored: Vec::new(),
      data_root: self.data_root.clone(),
    });

    Ok(self)
  }

  /// Sets the logical prefixes that every directory mount of this plan omits.
  ///
  /// # Errors
  ///
  /// Returns an error when a prefix is not a valid X-Ray logical path.
  pub(crate) fn ignoring(mut self, ignored: &[String]) -> XrfResult<Self> {
    let ignored: Vec<String> = ignored
      .iter()
      .map(|prefix| normalize(prefix).map(Cow::into_owned))
      .collect::<XrfResult<_>>()?;

    for mount in &mut self.mounts {
      if mount.kind == XraySourceKind::Directory {
        mount.ignored = ignored.clone();
      }
    }

    Ok(self)
  }

  /// Returns mounts in priority order.
  pub(crate) fn get_mounts(&self) -> &[XrayPlannedMount] {
    &self.mounts
  }

  /// Returns a plan with only the mounts of one source kind, in the same order.
  pub(crate) fn of_kind(&self, kind: XraySourceKind) -> Self {
    Self {
      mounts: self.mounts.iter().filter(|mount| mount.kind == kind).cloned().collect(),
      data_root: self.data_root.clone(),
    }
  }

  /// Returns whether the plan contains no mounts.
  #[cfg(test)]
  pub(crate) fn is_empty(&self) -> bool {
    self.mounts.is_empty()
  }

  /// Returns the number of planned mounts.
  pub(crate) fn len(&self) -> usize {
    self.mounts.len()
  }

  /// Returns whether a directory holds archive volumes directly.
  pub(crate) fn holds_volumes(path: &Path) -> bool {
    matches!(Self::scan_volumes(path), VolumeScan::Present)
  }

  /// Looks for volumes directly in a declared directory.
  fn scan_volumes(path: &Path) -> VolumeScan {
    let entries: xrf_fs::ReadDir = match xrf_fs::read_dir(path) {
      Ok(entries) => entries,
      Err(error) => {
        log::warn!("Cannot list declared directory {}: {error}", format_path(path));

        return VolumeScan::Unreadable;
      }
    };

    if entries.flatten().any(|entry| Self::is_volume(&entry.path())) {
      VolumeScan::Present
    } else {
      VolumeScan::Absent
    }
  }

  /// Returns whether a path is an archive volume file, by its extension.
  pub(crate) fn is_volume(path: &Path) -> bool {
    path.is_file() && ArchiveDescriptor::is_volume_path(path)
  }

  /// Returns whether a declared directory is the gamedata root itself.
  fn is_gamedata_root(fsgame: &FsgameFile, path: &Path) -> bool {
    fsgame
      .resolve(FsgameFile::DATA_ALIAS)
      .is_some_and(|gamedata| gamedata == path)
  }

  /// Returns whether a declared directory is the gamedata root or lies below it.
  fn is_inside_gamedata(fsgame: &FsgameFile, path: &Path) -> bool {
    fsgame
      .resolve(FsgameFile::DATA_ALIAS)
      .is_some_and(|gamedata| path.starts_with(gamedata))
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_testing::{GeneratedResources, GeneratedTree};

  use super::{VolumeScan, XrayMountPlan};

  fn directory(name: &str, files: &[&str]) -> PathBuf {
    GeneratedTree::fill_with(&format!("xray_mount_plan/{name}"), files, "").expect("scan root")
  }

  #[test]
  fn classifies_what_a_declared_directory_holds() {
    let with_volume: PathBuf = directory("scan_present", &["gamedata.db0", "readme.txt"]);
    let without: PathBuf = directory("scan_absent", &["readme.txt"]);

    assert_eq!(XrayMountPlan::scan_volumes(&with_volume), VolumeScan::Present);
    assert!(XrayMountPlan::holds_volumes(&with_volume));

    assert_eq!(XrayMountPlan::scan_volumes(&without), VolumeScan::Absent);
    assert!(!XrayMountPlan::holds_volumes(&without));

    xrf_fs::remove_dir_all(with_volume).expect("cleanup");
    xrf_fs::remove_dir_all(without).expect("cleanup");
  }

  #[test]
  fn reports_a_directory_it_cannot_list_as_unknown_rather_than_empty() {
    let absent: PathBuf = GeneratedResources::path("xray_mount_plan/scan_unreadable");

    let _ = xrf_fs::remove_dir_all(&absent);

    assert_eq!(XrayMountPlan::scan_volumes(&absent), VolumeScan::Unreadable);
    assert!(
      !XrayMountPlan::holds_volumes(&absent),
      "the predicate still answers honestly for its own question"
    );
  }
}
