use serde::Serialize;
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::Ltx;
use xrf_ltx_project::LtxProject;
use xrf_vfs::XrayLogicalPath;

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

  /// Reads the objects a new game releases, by name with the reason; a missing list releases nothing. Lists resolve
  /// under `project`'s dialect, so DLTX `mod_` files count.
  ///
  /// # Errors
  ///
  /// Returns an error naming the first list that does not read.
  pub fn read_new_game(project: &LtxProject) -> XrfResult<HashMap<String, Self>> {
    let mut released: HashMap<String, Self> = HashMap::new();

    for release in Self::ALL {
      let names: Vec<String> = release.read_released(project).map_err(|error| {
        XrfError::invalid(format!(
          "'{}', which lists what a new game releases, does not read: {error}",
          release.get_file()
        ))
      })?;

      for name in names {
        released.entry(name).or_insert(release);
      }
    }

    Ok(released)
  }

  /// Returns why a new game releases the object `name`, by its name in `released`. An inventory box is only ever
  /// removed, never replaced.
  pub fn find(released: &HashMap<String, Self>, name: &str, is_inventory_box: bool) -> Option<Self> {
    released
      .get(name)
      .copied()
      .filter(|release| *release != Self::ReplaceItems || !is_inventory_box)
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
