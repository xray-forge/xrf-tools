use xrf_error::XrfResult;
use xrf_game_alife::AlifeSwitching;
use xrf_game_contract::EntityKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_graph::{GraphLevel, WorldGraph};
use xrf_game_inventory::ItemPart;
use xrf_game_lighting::LightPart;
use xrf_game_movement::{LadderPart, MovementLadder};
use xrf_game_objects::{EntityName, ObjectSwitching, Placement, PlacementKey};
use xrf_game_simulation::CharacterPart;
use xrf_game_volumes::{LevelVolume, VolumeDefinition};
use xrf_math::glam::Vec3;
use xrf_visual::ObjectLight;

use crate::spawn::placement::placement_kind::PlacementKind;
use crate::spawn::story_object::StoryObject;

/// Object placed in a level: a creature, an item, a box of items, a prop, a ladder, a volume or a smart terrain. Its
/// name is the level's, a dot and one of its own, as in `[placement.zaton.old_camp]`. A new game places it, and a
/// ladder is placed each time its level is entered: a game saved before goes on without it. The player is the one
/// creature placed whose type is `actor`.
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
  /// Name that scripts know the object by. No other placement may have it.
  pub story_id: Option<String>,
  /// When A-Life has it online, in place of its entity's switching.
  pub switching: Option<AlifeSwitching>,
  /// Model it is drawn with, under `meshes`. An item without one has the model of its definition, and a
  /// creature that of its section in `system.ltx`.
  pub visual: Option<String>,
  /// How the item it is differs from a new one.
  pub item: ItemPart,
  /// Who the actor or stalker it is is, where its entity does not say.
  pub character: CharacterPart,
  /// Light it gives, as a lamp does. It is made with the level and stays where the object was placed.
  pub light: Option<LightPart>,
  /// Ladder it is. It exists only while its level is played, so it stands in the level's own directory.
  pub ladder: Option<LadderPart>,
  /// Lines of its own config, in place of its entity's custom data file, such as `"[logic]", "cfg = scripts\x.ltx"`. A
  /// section without a line, as `"[none]"`, keeps that file out.
  pub custom_data: Vec<String>,
  /// Volume the object has. Rules and state machines ask for it by the object's own name, without the level, and find
  /// nobody inside while another level is played.
  pub volume: Option<VolumeDefinition>,
}

impl PlacementDefinition {
  /// Returns the turn about the axes in radians.
  fn get_direction(&self) -> Vec3 {
    self.rotation.map(f32::to_radians)
  }

  /// Creates the light it gives, if any.
  pub(crate) fn create_light(&self) -> Option<ObjectLight> {
    self
      .light
      .as_ref()
      .map(|light| light.create_light(self.position, self.get_direction(), self.visual.as_deref()))
  }

  /// Creates the ladder it is, as the object `key`, if it is one.
  pub(crate) fn create_ladder(&self, key: PlacementKey) -> Option<MovementLadder> {
    self
      .ladder
      .as_ref()
      .map(|ladder| ladder.create_ladder(key, self.position, self.get_direction()))
  }

  /// Creates the volume it has, as the object `key`, if any.
  pub(crate) fn create_volume(&self, key: PlacementKey) -> Option<LevelVolume> {
    LevelVolume::place(
      key,
      self.position,
      self.get_direction(),
      &self.volume.as_ref()?.create_part(),
    )
  }

  /// Creates the placement of the object `name` on `level` of `graph`, at the level's vertex nearest to it.
  ///
  /// # Errors
  ///
  /// Returns an error for an empty `name`.
  pub(crate) fn create_placement(&self, name: &str, level: &GraphLevel, graph: &WorldGraph) -> XrfResult<Placement> {
    Ok(Placement {
      key: PlacementKey::new(Some(&level.name), name)?,
      level: level.id,
      story_id: self.story_id.as_deref().and_then(StoryObject::create_story_id),
      entity: EntityName::new(self.entity.get_name()),
      name: String::from(name),
      position: self.position,
      direction: self.get_direction(),
      game_vertex: graph.find_nearest_on_level(level.id, self.position),
      switching: self.switching.map(ObjectSwitching::from),
      custom_data: (!self.custom_data.is_empty()).then(|| self.custom_data.join("\n")),
    })
  }
}
