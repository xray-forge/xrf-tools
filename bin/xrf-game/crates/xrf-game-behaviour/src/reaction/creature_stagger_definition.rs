use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_contract::BoneGroupCheck;
use xrf_game_definition::{Definition, DefinitionLoader};

use crate::reaction::creature_stagger_kind::CreatureStaggerKind;
use crate::reaction::stagger_part::StaggerPart;

/// How hits wear creatures of a sort down until they stagger. xray16: `CCustomMonster`'s critical wounds.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
#[definition(kind = CreatureStaggerKind)]
pub struct CreatureStaggerDefinition {
  /// The power of hits that has it stagger.
  #[field(min = 0)]
  pub threshold: f32,
  /// The power of hits it gets over in a second.
  #[field(default = 0.0, min = 0)]
  pub recovery: f32,
  /// The parts of its body, each over bones of its own. A hit on any other bone staggers it by no motion.
  pub parts: Vec<StaggerPart>,
}

impl CreatureStaggerDefinition {
  /// Reads every stagger of `loader` by name. A part of no bone, and a bone of two parts, are failures,
  /// and a stagger of no parts is a warning.
  pub fn read_all(loader: &mut DefinitionLoader) -> BTreeMap<String, Arc<Self>> {
    let staggers: BTreeMap<String, Arc<Self>> = loader.read_shared();

    for (name, stagger) in &staggers {
      if stagger.parts.is_empty() {
        loader.push_warning::<Self>(name, "has no parts, so its creatures stagger by no motion");
      }

      BoneGroupCheck { name, path: "parts" }
        .run::<Self>(loader, stagger.parts.iter().map(|part| part.bones.as_slice()));
    }

    staggers
  }

  /// Returns what the motions it staggers by struck on `bone` are named; `None` for a bone of no part.
  pub(crate) fn find_motion(&self, bone: &str) -> Option<&str> {
    self
      .parts
      .iter()
      .find(|part| part.bones.iter().any(|covered| covered.eq_ignore_ascii_case(bone)))
      .map(|part| part.motion.as_str())
  }
}
