use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_contract::{BodyZones, BoneGroup};
use xrf_game_definition::{Definition, DefinitionLoader};

use crate::reaction::creature_stagger_kind::CreatureStaggerKind;
use crate::reaction::stagger_part::StaggerPart;

/// Staggering of creatures of a sort after enough hits, as critical wounds do in X-Ray's `CCustomMonster`.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
#[definition(kind = CreatureStaggerKind)]
pub struct CreatureStaggerDefinition {
  /// Total power of hits at which the creature staggers.
  #[field(min = 0)]
  pub threshold: f32,
  /// Power of hits the creature recovers from in a second.
  #[field(default = 0.0, min = 0)]
  pub recovery: f32,
  /// Parts of the body, each with its own bones. A hit on a bone outside every part plays no motion.
  pub parts: Vec<StaggerPart>,
}

impl CreatureStaggerDefinition {
  /// Reads every stagger of `loader` by name, with the bones that its parts have of `zones`.
  ///
  /// A part without bones and a bone in two parts are failures, and a stagger without parts is a warning.
  pub fn read_all(loader: &mut DefinitionLoader, zones: &BodyZones) -> BTreeMap<String, Arc<Self>> {
    let mut staggers: BTreeMap<String, Self> = loader.read();

    for (name, stagger) in &mut staggers {
      if stagger.parts.is_empty() {
        loader.push_warning::<Self>(name, "has no parts, so its creatures stagger by no motion");
      }

      zones.fill::<Self>(
        loader,
        name,
        "parts",
        stagger.parts.iter_mut().map(|part| BoneGroup {
          zones: &part.zones,
          bones: &mut part.bones,
        }),
      );
    }

    staggers
      .into_iter()
      .map(|(name, stagger)| (name, Arc::new(stagger)))
      .collect()
  }

  /// Returns the motion name of the part that holds `bone`, or `None` when no part does.
  pub(crate) fn find_motion(&self, bone: &str) -> Option<&str> {
    self
      .parts
      .iter()
      .find(|part| part.bones.iter().any(|covered| covered.eq_ignore_ascii_case(bone)))
      .map(|part| part.motion.as_str())
  }
}
