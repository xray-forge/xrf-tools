use std::fmt::{Display, Formatter, Result as FormatResult};
use std::path::Path;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use xrf_error::XrfResult;

use crate::mount::{FsgameFile, XrayMountPlan, XrayRootKind, XrayRootProbe};

/// Way a host path is turned into mounts.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum XrayMountMode {
  /// Mount the path as an installation when it declares one, else as a volume or volume set when it is one, else as a
  /// complete root.
  #[default]
  Auto,
  /// Mount the path as a complete X-Ray root, ignoring any fsgame file in it.
  Directory,
  /// Mount one archive volume, or every volume beneath a directory, each on its own.
  Volumes,
  /// Mount everything the path's fsgame file declares, failing without one.
  Installation,
  /// Mount the nearest installation at or above the path, or the path as a loose root when there is none.
  ContainingInstallation,
}

impl XrayMountMode {
  /// Every mode, in help text order.
  pub const ALL: [Self; 5] = [
    Self::Auto,
    Self::Directory,
    Self::Volumes,
    Self::Installation,
    Self::ContainingInstallation,
  ];

  /// Name of every mode, as [`Self::as_str`] gives it, in the order of [`Self::ALL`].
  pub const NAMES: [&'static str; 5] = [
    Self::Auto.as_str(),
    Self::Directory.as_str(),
    Self::Volumes.as_str(),
    Self::Installation.as_str(),
    Self::ContainingInstallation.as_str(),
  ];

  /// Returns the mode's name, as a command flag or a config value spells it.
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Auto => "auto",
      Self::Directory => "directory",
      Self::Volumes => "volumes",
      Self::Installation => "installation",
      Self::ContainingInstallation => "containing-installation",
    }
  }

  /// Plans the mounts of `path` under this mode.
  ///
  /// # Errors
  ///
  /// Returns an error when [`Self::Installation`] is asked for a path that declares none, a declared fsgame file cannot
  /// be read, decoded, or parsed, or the volumes are of two formats.
  pub(crate) fn plan(&self, path: impl AsRef<Path>) -> XrfResult<XrayMountPlan> {
    let path: &Path = path.as_ref();

    match self {
      // The probe classifies through the same function, so its description of a path always matches the plan. A
      // directory of volumes must not become a loose root, which would answer for `textures.db0` and not for its
      // assets.
      Self::Auto => XrayRootKind::of(path).plan(path),
      Self::Directory => XrayMountPlan::root(path),
      Self::Volumes => XrayMountPlan::nested_volumes(path),
      Self::Installation => XrayMountPlan::from_fsgame(path),
      Self::ContainingInstallation => {
        if Self::declares_installation(path) {
          return XrayMountPlan::from_fsgame(path);
        }

        match XrayRootProbe::implied_installation(path) {
          Some(install) => XrayMountPlan::from_fsgame(install),
          None => XrayMountPlan::root(path),
        }
      }
    }
  }

  /// Returns whether a directory holds an fsgame file.
  pub fn declares_installation(path: impl AsRef<Path>) -> bool {
    FsgameFile::find(path).is_some()
  }
}

impl Display for XrayMountMode {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    formatter.write_str(self.as_str())
  }
}

impl TryFrom<&str> for XrayMountMode {
  type Error = xrf_error::XrfError;

  fn try_from(value: &str) -> Result<Self, Self::Error> {
    Self::ALL
      .into_iter()
      .find(|mode| mode.as_str() == value)
      .ok_or_else(|| {
        xrf_error::XrfError::invalid(format!(
          "unknown source mode '{value}', expected {}",
          Self::NAMES.join(", ")
        ))
      })
  }
}

/// Parses a mode's name through [`TryFrom<&str>`].
impl FromStr for XrayMountMode {
  type Err = xrf_error::XrfError;

  fn from_str(value: &str) -> Result<Self, Self::Err> {
    Self::try_from(value)
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_testing::{GeneratedResources, GeneratedTree};

  use super::XrayMountMode;
  use crate::source::XraySourceKind;

  fn install(name: &str) -> PathBuf {
    let root: PathBuf = GeneratedResources::create_dir(&format!("xray_mount_mode/{name}")).expect("install root");

    xrf_fs::create_dir_all(root.join("gamedata").join("configs")).expect("gamedata");
    xrf_fs::write(
      root.join("fsgame.ltx"),
      "$fs_root$ = false| false| \n$game_data$ = false| true| $fs_root$| gamedata\\\n",
    )
    .expect("fsgame");

    root
  }

  fn volumes(name: &str, names: &[&str]) -> PathBuf {
    GeneratedTree::fill_with(&format!("xray_mount_mode/{name}"), names, "").expect("volumes root")
  }

  #[test]
  fn auto_reads_an_installation_it_is_pointed_at() {
    let root: PathBuf = install("auto_install");

    assert!(!XrayMountMode::Auto.plan(&root).expect("plan").is_empty());
    assert!(XrayMountMode::declares_installation(&root));
  }

  #[test]
  fn auto_does_not_search_upwards() {
    // Naming a subdirectory must not widen to the whole installation.
    let root: PathBuf = install("auto_subdirectory");
    let configs: PathBuf = root.join("gamedata").join("configs");

    let plan = XrayMountMode::Auto.plan(&configs).expect("plan");

    assert_eq!(plan.len(), 1, "only the named directory is planned");
    assert!(plan.get_mounts()[0].path.ends_with("configs"));
  }

  #[test]
  fn auto_mounts_a_named_volume_as_itself() {
    // Planning never reads the volume, so an empty file is enough. Its sibling volumes must not be mounted.
    let root: PathBuf = volumes("auto_volume", &["gamedata.db0", "textures.db1"]);
    let volume: PathBuf = root.join("gamedata.db0");

    let plan = XrayMountMode::Auto.plan(&volume).expect("plan");

    assert_eq!(plan.len(), 1);
    assert_eq!(plan.get_mounts()[0].origin, "volumes");
    assert_eq!(plan.get_mounts()[0].path, volume);
  }

  #[test]
  fn auto_still_mounts_a_directory_of_volumes() {
    let root: PathBuf = volumes("auto_volume_set", &["gamedata.db0", "textures.db1"]);

    let plan = XrayMountMode::Auto.plan(&root).expect("plan");

    assert_eq!(plan.len(), 1);
    assert_eq!(plan.get_mounts()[0].origin, "volumes");
    assert_eq!(plan.get_mounts()[0].path, root);
  }

  #[test]
  fn auto_leaves_a_volume_below_the_directory_unmounted() {
    // `Auto` takes only the volumes directly in a directory; `Volumes` is the recursive mode.
    let root: PathBuf = volumes("auto_nested_volume", &["gamedata.db0", "textures/textures.db1"]);

    let plan = XrayMountMode::Auto.plan(&root).expect("plan");

    assert_eq!(plan.len(), 1);
    assert_eq!(plan.get_mounts()[0].path, root);
  }

  #[test]
  fn volumes_mounts_every_volume_beneath_the_directory() {
    let root: PathBuf = volumes(
      "volumes_nested",
      &["gamedata.db0", "textures/textures.db1", "patches/xpatch.db"],
    );

    let plan = XrayMountMode::Volumes.plan(&root).expect("plan");
    let paths: Vec<PathBuf> = plan.get_mounts().iter().map(|mount| mount.path.clone()).collect();

    // Reverse of the merge order, which is the name order `Recurse` registers volumes in.
    assert_eq!(
      paths,
      vec![
        root.join("textures").join("textures.db1"),
        root.join("patches").join("xpatch.db"),
        root.join("gamedata.db0"),
      ]
    );
    assert!(
      plan
        .get_mounts()
        .iter()
        .all(|mount| mount.kind == XraySourceKind::Archive && mount.base.is_empty())
    );
  }

  #[test]
  fn volumes_mounts_a_named_volume_as_itself() {
    let root: PathBuf = volumes("volumes_named", &["gamedata.db0", "textures.db1"]);
    let volume: PathBuf = root.join("gamedata.db0");

    let plan = XrayMountMode::Volumes.plan(&volume).expect("plan");

    assert_eq!(plan.len(), 1);
    assert_eq!(plan.get_mounts()[0].path, volume);
  }

  #[test]
  fn volumes_plans_nothing_where_there_are_none() {
    let root: PathBuf = volumes("volumes_absent", &["readme.txt"]);

    assert!(XrayMountMode::Volumes.plan(&root).expect("plan").is_empty());
  }

  #[test]
  fn volumes_of_two_formats_are_refused_however_they_are_reached() {
    let flat: PathBuf = volumes("mixed_flat", &["base.db0", "textures.xrfdb"]);
    let nested: PathBuf = volumes("mixed_nested", &["base.db0", "textures/textures.xrfdb"]);

    for (root, mode) in [
      (&flat, XrayMountMode::Auto),
      (&flat, XrayMountMode::Volumes),
      (&nested, XrayMountMode::Volumes),
    ] {
      let error: String = mode.plan(root).expect_err("two formats are one set").to_string();

      assert!(
        error.contains("base.db0") && error.contains("textures.xrfdb"),
        "{error}"
      );
    }

    assert!(
      XrayMountMode::Auto.plan(flat.join("textures.xrfdb")).is_ok(),
      "one volume of them is a set of its own"
    );
  }

  #[test]
  fn containing_installation_searches_upwards() {
    let root: PathBuf = install("containing");
    let configs: PathBuf = root.join("gamedata").join("configs");

    let plan = XrayMountMode::ContainingInstallation.plan(&configs).expect("plan");

    assert!(
      plan
        .get_mounts()
        .iter()
        .any(|mount| mount.path.ends_with("gamedata") && mount.base.is_empty()),
      "the installation above the path is planned, not the path itself"
    );
  }

  #[test]
  fn containing_installation_prefers_a_declaration_at_the_path_itself() {
    let root: PathBuf = install("containing_self");

    let plan = XrayMountMode::ContainingInstallation.plan(&root).expect("plan");

    assert!(
      plan.get_mounts().iter().any(|mount| mount.path.ends_with("gamedata")),
      "a declaration here wins before the search walks up"
    );
  }

  #[test]
  fn directory_ignores_a_declaration_beside_it() {
    let root: PathBuf = install("directory_mode");

    let plan = XrayMountMode::Directory.plan(&root).expect("plan");

    assert_eq!(plan.len(), 1);
    assert_eq!(plan.get_mounts()[0].origin, "root");
  }

  #[test]
  fn installation_is_an_error_when_none_is_declared() {
    let root: PathBuf = install("installation_missing");

    assert!(XrayMountMode::Installation.plan(root.join("gamedata")).is_err());
  }

  #[test]
  fn parses_and_renders_its_names() {
    for (mode, name) in XrayMountMode::ALL.into_iter().zip(XrayMountMode::NAMES) {
      assert_eq!(mode.to_string(), name);
      assert_eq!(XrayMountMode::try_from(name).expect("round trip"), mode);
    }

    assert!(XrayMountMode::try_from("nonsense").is_err());
  }
}
