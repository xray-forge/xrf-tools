use xrf_collections::HashSet;
use xrf_model_definition::RigDefinition;

use crate::imported_model::ImportedModel;

/// Rigs of the models of one import, each defined once.
#[derive(Debug, Default)]
pub struct SharedRigs {
  rigs: Vec<SharedRig>,
  /// Models that keep a rig of their own.
  kept: HashSet<String>,
}

/// Rig that models use, and what makes them one kind of creature.
#[derive(Debug)]
struct SharedRig {
  name: String,
  rig: RigDefinition,
  /// Clip sets of all its models.
  clip_sets: Vec<String>,
}

impl SharedRigs {
  /// Creates rigs where each model of `kept`, by its name, keeps its own. Models that are not imported again may use a
  /// rig that an earlier import wrote, so it has to stay where it is.
  pub fn keeping(kept: HashSet<String>) -> Self {
    Self { rigs: Vec::new(), kept }
  }

  /// Returns the name of the rig that `model` uses: that of an earlier model with an equal rig that plays a clip set
  /// the two have in common, or else its own. Doors that happen to be equal stay apart.
  pub fn name_rig(&mut self, model: &ImportedModel) -> String {
    let clip_sets: &[String] = &model.definition.clip_sets;

    if !self.kept.contains(&model.name)
      && let Some(shared) = self
        .rigs
        .iter_mut()
        .find(|it| it.rig == model.rig && it.clip_sets.iter().any(|it| clip_sets.contains(it)))
    {
      for clip_set in clip_sets {
        if !shared.clip_sets.contains(clip_set) {
          shared.clip_sets.push(clip_set.clone());
        }
      }

      return shared.name.clone();
    }

    self.rigs.push(SharedRig {
      name: model.name.clone(),
      rig: model.rig.clone(),
      clip_sets: clip_sets.to_vec(),
    });

    model.name.clone()
  }
}
