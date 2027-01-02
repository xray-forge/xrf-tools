use xrf_game_definition::DefinitionValue;
use xrf_game_expression::{ExpressionFieldValue, ExpressionFields, ExpressionType};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::entity_roles::EntityRoles;
use crate::function::world::declared_value::DeclaredValue;
use crate::logic::quest::quest_template::QuestTemplate;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;
use crate::logic::state_machine::run::state_machine_error::StateMachineError;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::run::transition_instance_id::TransitionInstanceId;
use crate::logic::state_machine::run::world_state_machines::WorldStateMachines;
use crate::logic::trace::logic_cause::LogicCause;
use crate::logic::trace::logic_id::LogicId;
use crate::logic::wake::logic_wake::LogicWake;

impl<'w> GameObjectApi<'w> {
  /// Starts the `quest`, which has parameters, with `values` by their names, by the first of its starts whose condition
  /// holds now. Its actions run on the next tick. Returns which of the quests that run it is.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing changed, for a quest that is not declared or has no parameters, values that do not
  /// fit it, no start that holds, and too many quests started.
  pub fn start_quest(
    &mut self,
    quest: &str,
    values: &ExpressionFields,
  ) -> Result<StateMachineInstanceId, StateMachineError> {
    let definitions: &'w StateMachineDefinitions = self.context.logic.definitions.state_machines;
    let template: &QuestTemplate = self.find_quest_template(quest)?;
    let (state_machine, declared): (StateMachineId, &DeclaredStateMachine) = definitions.find_declared(quest)?;
    let refuse = |problem: String| StateMachineError::QuestValues {
      quest: String::from(quest),
      problem,
    };
    let values: ExpressionFields = template
      .check_values(quest, values, self.context.fact_definitions, |object: ObjectId| {
        self.context.objects.get_records().contains(object)
      })
      .map_err(refuse)?;
    let number: u32 = self
      .context
      .logic
      .state_machines
      .find_next_number()
      .ok_or(StateMachineError::TooManyQuests)?;
    let id: StateMachineInstanceId = StateMachineInstanceId {
      state_machine,
      subject: None,
      number: Some(number),
    };
    let started: DeclaredStateMachine = template
      .create(
        quest,
        &values,
        self.context.fact_definitions,
        self.context.logic.event_definitions,
      )
      .map_err(refuse)?;

    if let Some(problem) = self
      .get_entity_roles()
      .list_quest_problems(declared, |parameter| values.get(parameter).map(ToString::to_string))
      .into_iter()
      .next()
    {
      return Err(refuse(format!("the quest {problem}")));
    }

    let wake: LogicWake = LogicWake {
      fields: values.clone(),
      ..LogicWake::new(LogicCause::Entered)
    };
    let (_, start) = definitions
      .iter_transitions(state_machine)
      .zip(&started.transitions)
      .map(|((number, _), transition)| (number, transition))
      .filter(|(_, transition)| transition.from.as_ref() == Some(&started.initial))
      .find(|(number, transition)| {
        let transition_id: LogicId = LogicId::Transition(TransitionInstanceId::new(*number, id));

        self.evaluate(transition.condition.as_ref(), &wake, transition_id).holds
      })
      .ok_or_else(|| StateMachineError::QuestNotStarted {
        quest: String::from(quest),
      })?;
    let tick: u64 = self.context.tick;
    let state_machines: &mut WorldStateMachines = self.context.logic.state_machines;

    state_machines.start_quest(id, values, start, tick);

    Ok(id)
  }

  /// Returns the `quest` as it is written.
  ///
  /// # Errors
  ///
  /// Returns an error for one that is not declared, and for one without parameters, which starts by itself.
  pub(crate) fn find_quest_template(&self, quest: &str) -> Result<&'w QuestTemplate, StateMachineError> {
    let definitions: &'w StateMachineDefinitions = self.context.logic.definitions.state_machines;
    let (_, declared) = definitions.find_declared(quest)?;

    declared.template.as_ref().ok_or_else(|| StateMachineError::QuestStart {
      quest: String::from(quest),
    })
  }

  /// Returns what `value` gives a field or a parameter of the type `kind`: nothing for `none`, and for a value that is
  /// read and is none now.
  ///
  /// # Errors
  ///
  /// Returns the reason the text is no value of the type.
  pub(crate) fn find_value(
    &self,
    kind: ExpressionType,
    value: &DeclaredValue,
  ) -> Result<Option<ExpressionFieldValue>, String> {
    if kind == ExpressionType::Object {
      let object: Option<ObjectId> = value.object.as_ref().and_then(|object| self.find_object(object));

      return Ok(object.map(ExpressionFieldValue::Object));
    }

    let text: Option<String> = match &value.read {
      Some(read) => self.find_text(read),
      None if value.is_none() && kind != ExpressionType::Text => None,
      None => Some(value.text.clone()),
    };

    text
      .map(|text| {
        Ok(match kind {
          ExpressionType::Number => ExpressionFieldValue::Number(f32::parse(&text)?),
          ExpressionType::Integer => ExpressionFieldValue::Integer(i32::parse(&text)?),
          ExpressionType::Boolean => ExpressionFieldValue::Boolean(bool::parse(&text)?),
          ExpressionType::Definition => ExpressionFieldValue::Definition(text.into()),
          _ => ExpressionFieldValue::Text(text.into()),
        })
      })
      .transpose()
  }

  fn get_entity_roles(&self) -> EntityRoles<'_> {
    EntityRoles {
      items: self.context.inventory.items,
      creatures: self.context.creature_types,
      projectiles: self.context.combat.projectile_definitions,
      explosions: self.context.combat.explosion_definitions,
    }
  }
}
