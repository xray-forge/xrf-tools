use xrf_game_contract::{DamageTypeId, DamageTypeKind, EffectKind};
use xrf_game_definition::{DefinitionKind, DefinitionReference};
use xrf_game_effects::EffectId;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::logic::state_machine::run::state_machine_error::StateMachineError;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;

impl GameObjectApi<'_> {
  /// Returns the effect that `effect` names.
  ///
  /// # Errors
  ///
  /// Returns an error for a name that no definition declares.
  pub(crate) fn require_effect(&self, effect: &DefinitionReference<EffectKind>) -> Result<EffectId, GameActionError> {
    self
      .context
      .effects
      .definitions
      .find(effect.get_name())
      .ok_or_else(|| GameActionError::DefinitionNotFound {
        kind: EffectKind::NAME,
        name: String::from(effect.get_name()),
      })
  }

  /// Returns the damage type that `damage_type` names.
  ///
  /// # Errors
  ///
  /// Returns an error for a name that no definition declares.
  pub(crate) fn require_damage_type(
    &self,
    damage_type: &DefinitionReference<DamageTypeKind>,
  ) -> Result<DamageTypeId, GameActionError> {
    self
      .context
      .combat
      .damage_types
      .find(damage_type.get_name())
      .ok_or_else(|| GameActionError::DefinitionNotFound {
        kind: DamageTypeKind::NAME,
        name: String::from(damage_type.get_name()),
      })
  }

  /// Returns the id of the state machine `name` as it runs for `subject`, if it runs for one.
  ///
  /// # Errors
  ///
  /// Returns an error when no definition declares it, and when its subject is missing, gone or one too many.
  pub(crate) fn require_state_machine(
    &self,
    name: &str,
    subject: Option<ObjectId>,
  ) -> Result<StateMachineInstanceId, StateMachineError> {
    // A fact may name an object that is gone.
    if let Some(subject) = subject
      && !self.context.objects.get_records().contains(subject)
    {
      return Err(StateMachineError::SubjectNotFound {
        subject: subject.get_raw(),
      });
    }

    self
      .context
      .logic
      .definitions
      .state_machines
      .find_instance(name, subject)
  }
}
