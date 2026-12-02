use std::collections::HashMap;

use serde::Serialize;
use xrf_error::XrfResult;
use xrf_ltx::Ltx;
use xrf_ltx_project::LtxProject;
use xrf_spawn::{AlifeObject, ClsId};
use xrf_vfs::XrayLogicalPath;

use crate::report::LevelReport;

/// Reason a new game releases a spawned object before the actor first enters its level, as Anomaly's
/// `game_setup.script` does.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelSpawnRelease {
  /// Removed outright by `[remove_objects]` in `configs/plugins/new_game_setup.ltx`.
  RemoveObjects,
  /// Replaced by a script-placed item via `[replace_items]` in `configs/items/settings/dynamic_item_spawn.ltx`; the
  /// viewer does not place the replacement.
  ReplaceItems,
}

impl LevelSpawnRelease {
  /// Release configs below `configs`, as `game_setup.script` passes them to `ini_file`, with the section listing names
  /// and the release reason.
  const RELEASES: [(&'static str, &'static str, Self); 2] = [
    ("plugins\\new_game_setup.ltx", "remove_objects", Self::RemoveObjects),
    (
      "items\\settings\\dynamic_item_spawn.ltx",
      "replace_items",
      Self::ReplaceItems,
    ),
  ];

  /// Reads the spawned objects a new game releases by name, with reasons; missing or unreadable lists are skipped.
  /// Lists resolve under `project`'s dialect, so DLTX `mod_` files count.
  pub fn read_new_game(project: &LtxProject) -> HashMap<String, Self> {
    let mut released: HashMap<String, Self> = HashMap::new();

    for (file, section, release) in Self::RELEASES {
      match Self::read_released(project, file, section) {
        Ok(names) => {
          for name in names {
            released.entry(name).or_insert(release);
          }
        }
        Err(error) => LevelReport::unreadable_releases(file, &error),
      }
    }

    released
  }

  /// Returns why a new game releases `object`, by its name in `released`. Inventory box items are never replaced, only
  /// removed outright.
  pub fn find(released: &HashMap<String, Self>, object: &AlifeObject) -> Option<Self> {
    released
      .get(&object.header.name)
      .copied()
      .filter(|release| *release != Self::ReplaceItems || object.clsid != ClsId::SInvBox)
  }

  /// Lists the keys of `section` in `ltx`; empty when the section is missing.
  pub fn list_released(ltx: &Ltx, section: &str) -> Vec<String> {
    ltx
      .section(section)
      .map(|it| it.iter().map(|(name, _)| name.to_owned()).collect())
      .unwrap_or_default()
  }

  /// Reads one list's names after dialect patches; empty when the game lacks the list.
  fn read_released(project: &LtxProject, file: &str, section: &str) -> XrfResult<Vec<String>> {
    let path: XrayLogicalPath = project.config_path(file)?;

    if project.search().find(path.as_str())?.is_none() {
      return Ok(Vec::new());
    }

    Ok(Self::list_released(&project.read_resolution(&path)?.ltx, section))
  }
}
