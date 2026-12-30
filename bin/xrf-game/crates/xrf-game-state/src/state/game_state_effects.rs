use xrf_game_attributes::{AttributeId, AttributeName, AttributeRegistry};
use xrf_game_effects::{EffectDefinitions, EffectId, EffectRequest, EffectSource};
use xrf_game_objects::ObjectId;
use xrf_text::EditDistance;

use crate::state::game_attribute_command::GameAttributeCommand;
use crate::state::game_effect_command::GameEffectCommand;
use crate::state::game_effect_error::GameEffectError;
use crate::state::game_state::GameState;

impl GameState {
  /// Requests the change of `command`, which the next step of the effects makes.
  ///
  /// # Errors
  ///
  /// Returns an error for an object that is no living creature online, and for an unknown effect.
  pub(crate) fn change_effects(&mut self, command: GameEffectCommand) -> Result<(), GameEffectError> {
    let (creature, request): (u64, EffectRequest) = match command {
      GameEffectCommand::Apply { creature, effect } => (
        creature,
        EffectRequest::Apply {
          effect: self.find_effect(&effect)?,
          source: EffectSource::Command,
        },
      ),
      GameEffectCommand::Remove { creature, effect } => (
        creature,
        EffectRequest::Remove {
          effect: self.find_effect(&effect)?,
        },
      ),
      GameEffectCommand::RemoveAll { creature } => (creature, EffectRequest::RemoveAll),
    };
    let id: ObjectId = self.find_living(creature)?;
    let tick: u64 = self.progress.time.get_tick();

    self
      .world
      .stores
      .effect_requests
      .get_mut_or_default(id, tick)
      .requests
      .push(request);

    Ok(())
  }

  /// Sets the attribute of `command` at once, limited to its range.
  ///
  /// # Errors
  ///
  /// Returns an error for an object that is no living creature online, an attribute that is unknown or not stored, and
  /// a value that is no number.
  pub(crate) fn set_attribute(&mut self, command: GameAttributeCommand) -> Result<(), GameEffectError> {
    let GameAttributeCommand {
      creature,
      attribute,
      value,
    } = command;
    let id: ObjectId = self.find_living(creature)?;
    let registry: &AttributeRegistry = &self.static_data.attributes;
    let found: AttributeId = registry
      .resolve(&AttributeName::new(&attribute))
      .map_err(|reason| GameEffectError::UnknownAttribute { reason })?;

    if !registry.get(found).is_some_and(|definition| definition.is_stored()) {
      return Err(GameEffectError::NotStored { attribute });
    }

    if !value.is_finite() {
      return Err(GameEffectError::NotFinite { value });
    }

    let tick: u64 = self.progress.time.get_tick();

    self
      .world
      .stores
      .attributes
      .get_mut_or_default(id, tick)
      .set_base(found, value, registry);

    Ok(())
  }

  fn find_effect(&self, name: &str) -> Result<EffectId, GameEffectError> {
    let effects: &EffectDefinitions = &self.static_data.effects;

    effects.find(name).ok_or_else(|| GameEffectError::UnknownEffect {
      reason: match EditDistance::find_closest(name, effects.list_names()) {
        Some(closest) => format!("'{name}' is no effect of this game; did you mean '{closest}'?"),
        None => format!("'{name}' is no effect of this game"),
      },
    })
  }

  /// Returns the id of raw id `creature` if it is a living creature online.
  fn find_living(&self, creature: u64) -> Result<ObjectId, GameEffectError> {
    ObjectId::of_raw(creature)
      .filter(|id| self.world.objects.is_online(*id) && self.world.objects.is_alive(*id))
      .ok_or(GameEffectError::NoCreature { creature })
  }
}
