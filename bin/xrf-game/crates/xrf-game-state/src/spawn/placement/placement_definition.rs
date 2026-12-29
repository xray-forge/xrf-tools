use xrf_error::XrfResult;
use xrf_game_contract::EntityKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_graph::{GraphLevel, WorldGraph};
use xrf_game_objects::{EntityName, Placement, PlacementKey};
use xrf_game_volumes::VolumeDefinition;
use xrf_math::glam::Vec3;

use crate::spawn::placement::placement_kind::PlacementKind;
use crate::spawn::story_object::StoryObject;

/// Object placed in a level, beside those of the spawn: an item lying there or a volume. Its name is the level's, a dot
/// and one of its own, as in `[placement.zaton.old_camp]`. Only a new game places it: a game saved before goes on
/// without it.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = PlacementKind)]
pub struct PlacementDefinition {
  /// Entity the object is made from. A volume alone is a `space_restrictor`.
  pub entity: DefinitionReference<EntityKind>,
  /// Position in the level.
  #[field(unit = "metres")]
  pub position: Vec3,
  /// Turn about the axes: pitch, heading and bank. A positive heading turns to the left.
  #[field(default = "0, 0, 0", unit = "degrees")]
  pub rotation: Vec3,
  /// Name that scripts know the object by. No other object of the spawn may have it.
  pub story_id: Option<String>,
  /// Volume the object has. Rules and state machines ask for it by the object's own name, without the level.
  pub volume: Option<VolumeDefinition>,
}

impl PlacementDefinition {
  /// Creates the placement of the object `name` on `level` of `graph`, at the level's vertex nearest to it.
  ///
  /// # Errors
  ///
  /// Returns an error for an empty `name`.
  pub(crate) fn create_placement(&self, name: &str, level: &GraphLevel, graph: &WorldGraph) -> XrfResult<Placement> {
    Ok(Placement {
      key: PlacementKey::new(Some(&level.name), name)?,
      level: Some(level.id),
      story_id: self.story_id.as_deref().and_then(StoryObject::create_story_id),
      holder: None,
      entity: EntityName::new(self.entity.get_name()),
      name: String::from(name),
      position: self.position,
      direction: self.rotation.map(f32::to_radians),
      game_vertex: graph.find_nearest_on_level(level.id, self.position),
      switching: None,
      custom_data: None,
    })
  }
}
