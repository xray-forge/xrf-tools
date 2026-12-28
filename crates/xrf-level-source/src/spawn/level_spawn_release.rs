use serde::Serialize;
use xray_spawn::{AlifeObject, ClsId};
use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_ltx::Ltx;
use xrf_ltx_project::LtxProject;
use xrf_vfs::XrayLogicalPath;

use crate::report::LevelReport;

/// Reason a new game releases a spawned object before the actor first enters its level, as the extended
/// tree's `game_setup.script` does.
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
  /// Every release, in order; the first one listing an object applies.
  const ALL: [Self; 2] = [Self::RemoveObjects, Self::ReplaceItems];

  /// Returns the config that lists the objects, relative to `configs`, as `game_setup.script` passes it to `ini_file`.
  fn get_file(self) -> &'static str {
    match self {
      Self::RemoveObjects => "plugins\\new_game_setup.ltx",
      Self::ReplaceItems => "items\\settings\\dynamic_item_spawn.ltx",
    }
  }

  /// Returns the config section whose keys are the objects' names.
  fn get_section(self) -> &'static str {
    match self {
      Self::RemoveObjects => "remove_objects",
      Self::ReplaceItems => "replace_items",
    }
  }

  /// Reads the objects a new game releases, by name with the reason; missing or unreadable lists are skipped. Lists
  /// resolve under `project`'s dialect, so DLTX `mod_` files count.
  pub fn read_new_game(project: &LtxProject) -> HashMap<String, Self> {
    let mut released: HashMap<String, Self> = HashMap::new();

    for release in Self::ALL {
      match release.read_released(project) {
        Ok(names) => {
          for name in names {
            released.entry(name).or_insert(release);
          }
        }
        Err(error) => LevelReport::unreadable_releases(release.get_file(), &error),
      }
    }

    released
  }

  /// Returns why a new game releases `object`, by its name in `released`. An inventory box is only ever removed, never
  /// replaced.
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

  /// Reads the names in this release's list after dialect patches; empty when the game lacks the list.
  fn read_released(self, project: &LtxProject) -> XrfResult<Vec<String>> {
    let path: XrayLogicalPath = project.config_path(self.get_file())?;

    if project.search().find(path.as_str())?.is_none() {
      return Ok(Vec::new());
    }

    Ok(Self::list_released(
      &project.read_resolution(&path)?.ltx,
      self.get_section(),
    ))
  }
}
