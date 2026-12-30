use serde::Serialize;
use xrf_game_contract::BodyZoneKind;
use xrf_game_definition::{Definition, DefinitionReference};

/// Bones on which hits have the same effect.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct BoneScaleGroup {
  /// Body zones in the group.
  pub zones: Vec<DefinitionReference<BodyZoneKind>>,
  /// Bones of the creature's model in the group, beside those of its zones.
  pub bones: Vec<String>,
  /// Factor on the health that a burn or a wound takes.
  #[field(min = 0)]
  pub hit: f32,
  /// Factor on the size of the wound the hit opens.
  #[field(min = 0)]
  pub wound: f32,
}
