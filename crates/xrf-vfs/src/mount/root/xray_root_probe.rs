use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::mount::{FsgameFile, XrayMountPlan, XrayRootKind};
use crate::path::XrayLogicalPath;

/// Description of a path before it is mounted.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XrayRootProbe {
  /// Detected kind of the path.
  pub kind: XrayRootKind,
  /// Well-known directories found directly beneath the path.
  pub evidence: Vec<String>,
  /// Number of sources the path plans into; zero when it plans into none or cannot be planned.
  pub mounts: usize,
  /// Reason the path cannot be planned, such as volumes of two formats; `None` when it can.
  pub error: Option<String>,
}

impl XrayRootProbe {
  /// Directory that, together with `textures`, identifies an X-Ray root: `fsgame.ltx` defines `$game_meshes$` and
  /// `$game_textures$` relative to `$game_data$`.
  const MESHES_DIRECTORY: &str = "meshes";
  const TEXTURES_DIRECTORY: &str = "textures";

  /// Directories a probe reports as evidence, in report order; only `meshes` and `textures` identify a root.
  const PROBED_ENTRIES: [&str; 5] = [
    "configs",
    Self::MESHES_DIRECTORY,
    Self::TEXTURES_DIRECTORY,
    "sounds",
    "spawns",
  ];

  /// Describes `path` without opening or indexing its sources.
  pub fn describe(path: impl AsRef<Path>) -> Self {
    let path: &Path = path.as_ref();

    if !path.exists() {
      return Self {
        kind: XrayRootKind::Missing,
        evidence: Vec::new(),
        mounts: 0,
        error: None,
      };
    }

    let evidence: Vec<String> = Self::find_evidence(path);
    let kind: XrayRootKind = XrayRootKind::of(path);

    let plan: XrayMountPlan = match kind.plan(path) {
      Ok(plan) => plan,
      Err(error) => {
        return Self {
          kind,
          evidence,
          mounts: 0,
          error: Some(error.to_string()),
        };
      }
    };

    Self {
      // Planning accepts any readable directory, so one holding nothing an engine would load is reported as
      // unrecognized.
      kind: if kind == XrayRootKind::Root && evidence.is_empty() {
        XrayRootKind::Unrecognized
      } else {
        kind
      },
      evidence,
      mounts: plan.len(),
      error: None,
    }
  }

  /// Finds the X-Ray root a host asset path sits in.
  ///
  /// It is the nearest ancestor holding both `meshes` and `textures`, so a nested `textures` directory does not hide
  /// the real root. Without one, it is the parent of the nearest asset directory above the file.
  pub fn implied_root(asset: impl AsRef<Path>) -> Option<PathBuf> {
    let asset: &Path = asset.as_ref();

    Self::find_complete_root(asset).or_else(|| Self::find_partial_root(asset))
  }

  /// Returns the logical path of a loose file relative to its [`Self::implied_root`].
  pub fn implied_logical_path(asset: impl AsRef<Path>) -> Option<XrayLogicalPath> {
    let asset: &Path = asset.as_ref();
    let root: PathBuf = Self::implied_root(asset)?;
    let components: Vec<&str> = asset
      .strip_prefix(&root)
      .ok()?
      .components()
      .map(|component| component.as_os_str().to_str())
      .collect::<Option<Vec<&str>>>()?;

    XrayLogicalPath::new(&components.join("\\")).ok()
  }

  /// Finds the nearest ancestor of an asset that holds an fsgame file.
  pub(crate) fn implied_installation(asset: &Path) -> Option<PathBuf> {
    asset
      .ancestors()
      .skip(1)
      .find(|candidate| FsgameFile::find(candidate).is_some())
      .map(Path::to_path_buf)
  }

  /// Returns whether a directory holds archive volumes directly.
  pub fn holds_volumes(path: impl AsRef<Path>) -> bool {
    XrayMountPlan::holds_volumes(path.as_ref())
  }

  /// Returns whether a path is an archive volume file, by its extension.
  pub fn is_volume(path: impl AsRef<Path>) -> bool {
    XrayMountPlan::is_volume(path.as_ref())
  }

  fn find_evidence(path: &Path) -> Vec<String> {
    Self::PROBED_ENTRIES
      .iter()
      .filter(|entry| path.join(entry).is_dir())
      .map(|entry| String::from(*entry))
      .collect()
  }

  /// Finds the nearest ancestor holding both `meshes` and `textures`.
  fn find_complete_root(asset: &Path) -> Option<PathBuf> {
    asset
      .ancestors()
      .skip(1)
      .find(|candidate| {
        candidate.join(Self::MESHES_DIRECTORY).is_dir() && candidate.join(Self::TEXTURES_DIRECTORY).is_dir()
      })
      .map(Path::to_path_buf)
  }

  /// Finds the parent of the nearest asset directory above the file, for a tree holding only one of them.
  fn find_partial_root(asset: &Path) -> Option<PathBuf> {
    asset
      .ancestors()
      .skip(1)
      .find(|candidate| {
        candidate
          .file_name()
          .and_then(|name| name.to_str())
          .is_some_and(|name| {
            name.eq_ignore_ascii_case(Self::MESHES_DIRECTORY) || name.eq_ignore_ascii_case(Self::TEXTURES_DIRECTORY)
          })
      })
      .and_then(Path::parent)
      .map(Path::to_path_buf)
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use xrf_testing::GeneratedTree;

  use super::{XrayRootKind, XrayRootProbe};

  fn tree(name: &str, directories: &[&str], files: &[(&str, &str)]) -> PathBuf {
    let root: PathBuf = GeneratedTree::fill(&format!("xray_root_probe/{name}"), files).expect("probe root");

    for directory in directories {
      xrf_fs::create_dir_all(root.join(directory)).expect("probe directory");
    }

    root
  }

  #[test]
  fn reports_a_loose_root_with_the_entries_it_found() {
    let root: PathBuf = tree("loose", &["configs", "meshes", "textures"], &[]);

    let probe: XrayRootProbe = XrayRootProbe::describe(&root);

    assert_eq!(probe.kind, XrayRootKind::Root);
    assert_eq!(probe.evidence, vec!["configs", "meshes", "textures"]);
    assert_eq!(probe.mounts, 1);
  }

  #[test]
  fn reports_an_installation_it_is_pointed_at() {
    let root: PathBuf = tree(
      "installation",
      &["gamedata/configs"],
      &[(
        "fsgame.ltx",
        "$fs_root$ = false| false| \n$game_data$ = false| true| $fs_root$| gamedata\\\n",
      )],
    );

    let probe: XrayRootProbe = XrayRootProbe::describe(&root);

    assert_eq!(probe.kind, XrayRootKind::Installation);
    assert!(probe.mounts > 0);
  }

  #[test]
  fn reports_an_enhanced_edition_installation_by_its_game_named_fsgame() {
    // Only the fsgame file identifies the root of an Enhanced Edition.
    let root: PathBuf = tree(
      "enhanced_edition",
      &["gamedata/textures", "resources"],
      &[(
        "fsgame_soc.ltx",
        "$arch_dir$ = false| false| $fs_root$\n$game_data$ = false| true| $fs_root$| gamedata\\\n",
      )],
    );

    let probe: XrayRootProbe = XrayRootProbe::describe(&root);

    assert_eq!(probe.kind, XrayRootKind::Installation);
    assert!(probe.evidence.is_empty());
    assert_eq!(probe.mounts, 1);
  }

  #[test]
  fn reports_a_directory_of_volumes() {
    let root: PathBuf = tree("volumes", &[], &[("gamedata.db0", ""), ("textures.db1", "")]);

    let probe: XrayRootProbe = XrayRootProbe::describe(&root);

    assert_eq!(probe.kind, XrayRootKind::Volumes);
    assert_eq!(probe.mounts, 1);
  }

  #[test]
  fn says_why_a_directory_of_two_formats_plans_into_nothing() {
    let root: PathBuf = tree("mixed_volumes", &[], &[("gamedata.db0", ""), ("textures.xrfdb", "")]);

    let probe: XrayRootProbe = XrayRootProbe::describe(&root);

    assert_eq!(probe.kind, XrayRootKind::Volumes);
    assert_eq!(probe.mounts, 0);
    assert!(
      probe
        .error
        .as_deref()
        .is_some_and(|error| error.contains("gamedata.db0") && error.contains("textures.xrfdb")),
      "{probe:?}"
    );
  }

  #[test]
  fn refuses_to_call_a_source_repository_game_data() {
    // A repository plans as a root like game data does; only the missing evidence tells them apart.
    let root: PathBuf = tree("repository", &["src/engine/configs", "target/gamedata"], &[]);

    let probe: XrayRootProbe = XrayRootProbe::describe(&root);

    assert_eq!(probe.kind, XrayRootKind::Unrecognized);
    assert!(probe.evidence.is_empty());
  }

  #[test]
  fn names_a_loose_file_by_its_logical_path_inside_the_implied_root() {
    let root: PathBuf = tree("implied_logical_path", &["meshes", "textures/ston"], &[]);
    let texture: PathBuf = root.join("textures").join("ston").join("Ston_Beton05.dds");

    assert_eq!(XrayRootProbe::implied_root(&texture), Some(root.clone()));
    assert_eq!(
      XrayRootProbe::implied_logical_path(&texture).map(|path| path.as_str().to_owned()),
      Some(String::from("textures\\ston\\ston_beton05.dds"))
    );

    // A file beside the root is inside no root.
    let beside: PathBuf = root.parent().expect("scratch root has a parent").join("loose.dds");

    assert_eq!(
      XrayRootProbe::implied_logical_path(&beside),
      None,
      "a file beside the root is not inside it"
    );
  }

  #[test]
  fn reports_a_path_that_is_not_there() {
    let root: PathBuf = tree("missing", &[], &[]);

    let probe: XrayRootProbe = XrayRootProbe::describe(root.join("absent"));

    assert_eq!(probe.kind, XrayRootKind::Missing);
    assert_eq!(probe.mounts, 0);
    assert!(probe.evidence.is_empty());
  }

  #[test]
  fn implies_the_root_holding_meshes_and_textures() {
    let root: PathBuf = tree("implied_gamedata", &["meshes/actors", "textures/act"], &[]);
    let visual: PathBuf = root.join("meshes/actors/stalker.ogf");

    assert_eq!(XrayRootProbe::implied_root(&visual).as_deref(), Some(root.as_path()));
  }

  #[test]
  fn implies_no_root_where_no_ancestor_looks_like_one() {
    let root: PathBuf = tree("implied_loose", &["desktop"], &[]);
    let visual: PathBuf = root.join("desktop/wpn_m4_hud.ogf");

    assert_eq!(XrayRootProbe::implied_root(&visual), None);
  }

  #[test]
  fn implies_the_root_of_a_tree_holding_only_one_asset_directory() {
    let root: PathBuf = tree("implied_textures_only", &["textures/act"], &[]);

    assert_eq!(
      XrayRootProbe::implied_root(root.join("textures/act/act_arm_1.dds")).as_deref(),
      Some(root.as_path())
    );

    let meshes: PathBuf = tree("implied_meshes_only", &["meshes/dynamics"], &[]);

    assert_eq!(
      XrayRootProbe::implied_root(meshes.join("meshes/dynamics/wpn.ogf")).as_deref(),
      Some(meshes.as_path())
    );
  }

  #[test]
  fn implies_a_complete_root_over_the_asset_directory_the_file_sits_in() {
    // Both rules match this file, and the complete root must win over the nested `textures`.
    let root: PathBuf = tree("implied_complete_wins", &["meshes", "textures/act/textures"], &[]);
    let texture: PathBuf = root.join("textures/act/textures/act_arm_1.dds");

    assert_eq!(XrayRootProbe::implied_root(&texture).as_deref(), Some(root.as_path()));
  }

  #[test]
  fn implies_the_nearest_root_when_one_tree_nests_another() {
    // An addon unpacked inside a gamedata tree resolves against itself.
    let outer: PathBuf = tree(
      "implied_nested",
      &["meshes", "textures", "mods/addon/meshes", "mods/addon/textures"],
      &[],
    );
    let inner: PathBuf = outer.join("mods/addon");
    let visual: PathBuf = inner.join("meshes/wpn.ogf");

    assert_eq!(XrayRootProbe::implied_root(&visual).as_deref(), Some(inner.as_path()));
  }

  #[test]
  fn implies_a_root_by_its_directories_rather_than_a_meshes_component() {
    let root: PathBuf = tree("implied_misleading", &["meshes/meshes", "textures"], &[]);
    let visual: PathBuf = root.join("meshes/meshes/wpn.ogf");

    assert_eq!(XrayRootProbe::implied_root(&visual).as_deref(), Some(root.as_path()));
  }

  #[test]
  fn implies_no_root_for_a_path_with_no_parent() {
    assert_eq!(XrayRootProbe::implied_root(Path::new("wpn.ogf")), None);
  }
}
