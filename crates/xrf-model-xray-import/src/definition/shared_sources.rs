use xrf_collections::{HashMap, HashSet};
use xrf_model_definition::MaterialRemap;

use crate::imported_model::ImportedModel;

/// glTF files of the models of one import, where those that differ in materials alone share one.
#[derive(Debug, Default)]
pub struct SharedSources {
  /// Files by [`ImportedModel::key`]. Several have one where no renaming of materials turns one into another.
  sources: HashMap<[u8; 16], Vec<SharedSource>>,
  /// Models that keep a file of their own.
  kept: HashSet<String>,
}

/// File that models share.
#[derive(Debug)]
struct SharedSource {
  path: String,
  /// Material of each part.
  materials: Vec<String>,
}

impl SharedSource {
  /// Lists what turns the materials of the file into `materials`, or returns `None` when one would become two.
  fn list_remaps(&self, materials: &[String]) -> Option<Vec<MaterialRemap>> {
    let mut remaps: Vec<MaterialRemap> = Vec::new();

    for (from, to) in self.materials.iter().zip(materials) {
      match remaps.iter().find(|it| it.from == *from) {
        Some(remap) if remap.to != *to => return None,
        Some(_) => {}
        None => remaps.push(MaterialRemap {
          from: from.clone(),
          to: to.clone(),
        }),
      }
    }

    remaps.retain(|it| it.from != it.to);

    Some(remaps)
  }
}

impl SharedSources {
  /// Creates files where each model of `kept`, by its name, keeps its own. Models that are not imported again may use a
  /// file that an earlier import wrote, so it has to stay where it is.
  pub fn keeping(kept: HashSet<String>) -> Self {
    Self {
      sources: HashMap::default(),
      kept,
    }
  }

  /// Makes `model` a variant of an earlier model that differs in materials alone: its definition then names the file of
  /// that model, and the materials to draw instead.
  ///
  /// Returns whether it did, in which case the file of `model` itself is not needed.
  pub fn share(&mut self, model: &mut ImportedModel) -> bool {
    let sources: &mut Vec<SharedSource> = self.sources.entry(model.key).or_default();

    if !self.kept.contains(&model.name)
      && let Some((source, remaps)) = sources
        .iter()
        .find_map(|it| Some((it, it.list_remaps(&model.materials)?)))
    {
      model.definition.source.clone_from(&source.path);
      model.definition.material_remaps = remaps;

      if let Some(clip_set) = &mut model.clip_set {
        clip_set.source.clone_from(&source.path);
      }

      return true;
    }

    sources.push(SharedSource {
      path: model.definition.source.clone(),
      materials: model.materials.clone(),
    });

    false
  }
}
