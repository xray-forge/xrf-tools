use std::sync::Arc;

use xrf_definition::DefinitionEntry;

use crate::model::material_remap::MaterialRemap;

/// What a model is drawn from, read from its definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelSource {
  /// Path of its glTF file from the root of the game data.
  pub path: String,
  /// Materials it draws in place of those in the file.
  pub material_remaps: Vec<MaterialRemap>,
  /// Path of the file that declares the definition.
  pub definition: Arc<str>,
}

impl ModelSource {
  /// Reads the source of a model, or `None` for one that names no file. A replacement that lacks a name is left out,
  /// which the schema reports.
  pub(crate) fn read(entry: &DefinitionEntry) -> Option<Self> {
    let read_name = |number: u32, name: &str| {
      entry
        .get_text(&format!("material_remaps.{number}.{name}"))
        .map(String::from)
    };

    Some(Self {
      path: String::from(entry.get_text("source")?),
      material_remaps: entry
        .list_numbers("material_remaps")
        .into_iter()
        .filter_map(|it| {
          Some(MaterialRemap {
            from: read_name(it, "from")?,
            to: read_name(it, "to")?,
          })
        })
        .collect(),
      definition: Arc::clone(&entry.get_location().file),
    })
  }
}
