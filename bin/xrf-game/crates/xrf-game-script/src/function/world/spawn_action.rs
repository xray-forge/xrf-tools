use xrf_game_contract::EntityKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_objects::{EntityName, ObjectPlace};
use xrf_math::glam::Vec3;

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_context::ScriptContext;
use crate::api::spawn_error::SpawnError;
use crate::function::action::game_action_error::GameActionError;
use crate::function::action::game_action_requirement::GameActionRequirement;
use crate::function::game_action::GameAction;

/// Creates a monster or stalker online at full health at once. A stalker gets a character and its supplies.
#[derive(Clone, Debug, Definition)]
pub struct SpawnAction {
  /// Entity of the creature.
  pub creature: DefinitionReference<EntityKind>,
  /// Place of the creature in engine space, on the ground there if creatures walk on any; 4 metres ahead of the player
  /// without one.
  #[field(unit = "metres")]
  pub position: Option<Vec3>,
}

impl SpawnAction {
  /// Distance in metres from the player to a creature without a place of its own, along the view.
  const AHEAD: f32 = 4.0;

  /// Returns the place of the creature, facing as an object that `alife():create` makes. It is on the player's level.
  fn find_place(&self, context: &ScriptContext<'_>) -> Result<ObjectPlace, SpawnError> {
    let standing: ObjectPlace = context.objects.get_place(context.player).ok_or(SpawnError::NoPlayer)?;
    let position: Vec3 = self.position.unwrap_or_else(|| {
      let view: Vec3 = context
        .movement
        .character_bodies
        .get(context.player)
        .map_or(Vec3::Z, |body| body.get_camera().get_forward());

      standing.position + (view * Vec3::new(1.0, 0.0, 1.0)).normalize_or(Vec3::Z) * Self::AHEAD
    });

    Ok(ObjectPlace {
      position: context
        .navigation
        .mesh
        .and_then(|mesh| mesh.find_ground(position, 0.0))
        .map_or(position, |ground| ground.position),
      direction: Vec3::ZERO,
      ..standing
    })
  }
}

impl GameAction for SpawnAction {
  const NAME: &'static str = "spawn";

  type Subject = ();

  fn get_requirement(&self) -> Option<GameActionRequirement> {
    Some(GameActionRequirement::Creature(EntityName::new(
      self.creature.get_name(),
    )))
  }

  fn run(&self, api: &mut GameObjectApi<'_>, (): ()) -> Result<(), GameActionError> {
    let place: ObjectPlace = self.find_place(&api.context)?;
    let ScriptContext {
      objects,
      inventory,
      creature_spawner,
      ..
    } = &mut api.context;

    creature_spawner.spawn(objects, inventory, &EntityName::new(self.creature.get_name()), place)?;

    Ok(())
  }
}
