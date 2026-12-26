use xrf_collections::{HashMap, HashSet};

/// Generator of names for a decompiled scene's objects, `<prefix>_0000` upwards, as the Level Editor names new objects
/// (`EScene::GenObjectName`).
///
/// One instance names a whole scene, so names are unique across it.
#[derive(Clone, Debug, Default)]
pub struct LevelObjectNames {
  next_numbers: HashMap<String, u32>,
  /// Names the level itself keeps, such as an entity's, which are never generated.
  reserved: HashSet<String>,
}

impl LevelObjectNames {
  /// Reserves `name`, so that it is never generated.
  pub fn reserve(&mut self, name: &str) {
    self.reserved.insert(name.to_lowercase());
  }

  /// Returns the next free name of `prefix`, lowercased as in the editor.
  pub fn get_next(&mut self, prefix: &str) -> String {
    let prefix: String = prefix.to_lowercase();
    let number: &mut u32 = self.next_numbers.entry(prefix.clone()).or_default();

    loop {
      let name: String = format!("{prefix}_{number:04}");

      *number += 1;

      if !self.reserved.contains(&name) {
        return name;
      }
    }
  }

  /// Returns the next free name for the last component of a game path: `ambient\air_2` gives `air_2_0000`.
  pub fn get_next_after_file(&mut self, path: &str) -> String {
    self.get_next(path.rsplit(['\\', '/']).next().unwrap_or_default())
  }
}
