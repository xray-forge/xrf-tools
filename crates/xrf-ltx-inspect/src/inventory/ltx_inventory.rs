use serde::Serialize;

use crate::inventory::{LtxInventoryFile, LtxInventoryRole};

/// Every config of a project, with its role.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxInventory {
  /// Configs sorted by engine identity.
  pub files: Vec<LtxInventoryFile>,
}

impl LtxInventory {
  /// Returns a config's entry by engine identity.
  pub fn find(&self, path: &str) -> Option<&LtxInventoryFile> {
    self.files.iter().find(|file| file.path == path)
  }

  /// Returns the sorted configs that no other includes and whose resolution reaches a config, itself among them.
  ///
  /// A config that only a loop of includes reaches returns none, since nothing resolves it.
  /// An attachment returns none, since the config it patches is not recorded, and neither does a schema file, which
  /// is read together with the others and not resolved as a config.
  pub fn list_entry_points_of(&self, path: &str) -> Vec<String> {
    let mut reached: Vec<String> = Vec::new();
    let mut pending: Vec<String> = vec![String::from(path)];
    let mut seen: Vec<String> = vec![String::from(path)];

    while let Some(current) = pending.pop() {
      let Some(file) = self.find(&current) else {
        continue;
      };

      if matches!(file.role, LtxInventoryRole::Attachment | LtxInventoryRole::SchemaFile) {
        continue;
      }

      if file.included_by.is_empty() {
        reached.push(current);

        continue;
      }

      for includer in &file.included_by {
        if seen.iter().any(|held| held == includer) {
          continue;
        }

        seen.push(includer.clone());
        pending.push(includer.clone());
      }
    }

    // Sorted, as the project lists its configs.
    reached.sort();

    reached
  }
}
