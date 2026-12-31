use std::fmt::{self, Debug, Formatter};
use std::sync::{Arc, LazyLock};

use serde::{Serialize, Serializer};
use xrf_definition::DefinitionSyntax;
use xrf_game_definition::{
  DefinitionFieldSchema, DefinitionFields, DefinitionItem, DefinitionPart, DefinitionReader, DefinitionSchema,
  DefinitionShape, DefinitionVariant, DefinitionVariants,
};
use xrf_game_expression::{ExpressionEntity, ExpressionRole, ExpressionRoles};
use xrf_game_objects::ObjectId;
use xrf_ltx::LtxValue;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::bound_action::BoundAction;
use crate::function::action::game_action_command::GameActionCommand;
use crate::function::action::game_action_error::GameActionError;
use crate::function::action::game_action_name::GameActionName;
use crate::function::action::read_action::ReadAction;
use crate::function::declaration::game_function_declaration::GameFunctionDeclaration;
use crate::function::declaration::game_function_subject_kind::GameFunctionSubjectKind;
use crate::function::world::emit_event_action::EmitEventAction;
use crate::logic::state_machine::declared::state_machine_entry::StateMachineEntry;

/// Action as a definition's record writes it: `{ action = set_health, entity = guide, health = 0.5 }`.
///
/// The word of `action` picks the fields beside it: the entity it is asked of, unless it is about the world, and the
/// parameters its function declares.
pub struct GameActionCall {
  /// Fields as written, for tools.
  text: Arc<str>,
  /// Name of the action.
  action: &'static str,
  /// Parameters as written, by path.
  parameters: DefinitionFields,
  /// Entity it is asked of.
  entity: Option<ExpressionEntity>,
  /// Entities its parameters name.
  entities: Vec<ExpressionEntity>,
  run: Box<BoundAction>,
  /// State machine it has enter a state.
  entry: Option<StateMachineEntry>,
  /// Event it emits.
  emitted: Option<EmitEventAction>,
}

impl GameActionCall {
  /// Returns the fields as written, by name.
  pub fn get_text(&self) -> &str {
    &self.text
  }

  /// Returns the fields as written, sharing the text.
  pub(crate) fn share_text(&self) -> Arc<str> {
    Arc::clone(&self.text)
  }

  /// Returns the entity it is asked of, if it names one.
  pub fn get_entity(&self) -> Option<&ExpressionEntity> {
    self.entity.as_ref()
  }

  /// Creates the command that runs the action for `object`, the entity it is asked of, with those of `roles` that it
  /// names.
  pub fn create_command(&self, object: Option<ObjectId>, roles: &ExpressionRoles) -> GameActionCommand {
    let mut command: GameActionCommand = GameActionCommand::new(self.action, object.map(ObjectId::get_raw));

    for (path, value) in self.parameters.iter() {
      // A list was read as one already, so its texts split.
      let text: String = DefinitionSyntax::split_texts(value)
        .ok()
        .filter(|_| !matches!(value, LtxValue::Text(_)))
        .map_or_else(|| value.to_string(), |texts| texts.join(", "));

      command = command.with_parameter(path, text);
    }

    command.roles = self
      .list_roles()
      .filter_map(|role| {
        let name: &str = role.get_name();

        Some((String::from(name), roles.get(name)?.get_raw()))
      })
      .collect();

    command
  }

  /// Returns whether it names the entity it is asked of.
  pub(crate) fn has_entity(&self) -> bool {
    self.entity.is_some()
  }

  /// Returns the state machine it has enter a state, if it moves one.
  pub(crate) fn get_entry(&self) -> Option<&StateMachineEntry> {
    self.entry.as_ref()
  }

  /// Returns the name of the state machine it has enter a state, if it moves one.
  pub(crate) fn get_started(&self) -> Option<&str> {
    self.get_entry().map(|entry| entry.state_machine.as_str())
  }

  /// Returns the event it emits, if it emits one.
  pub fn get_emitted(&self) -> Option<&EmitEventAction> {
    self.emitted.as_ref()
  }

  /// Returns the roles by which it names an entity: the one it is asked of and those of its parameters.
  pub fn list_roles(&self) -> impl Iterator<Item = &ExpressionRole> {
    self
      .entity
      .iter()
      .chain(&self.entities)
      .filter_map(|entity| match entity {
        ExpressionEntity::Role(role) => Some(role),
        _ => None,
      })
  }

  /// Runs the action for the entities `api` holds.
  ///
  /// # Errors
  ///
  /// Refuses an entity that is not there, and what the action itself refuses.
  pub(crate) fn run(&self, api: &mut GameObjectApi<'_>) -> Result<(), GameActionError> {
    let entity: Option<ObjectId> = self
      .entity
      .as_ref()
      .map(|entity| api.find_entity(entity).ok_or(GameActionError::EntityNotFound))
      .transpose()?;

    (self.run)(api, entity)
  }

  fn describe_action() -> DefinitionFieldSchema {
    DefinitionFieldSchema::new::<GameActionName>("action", "What it does.")
  }

  fn describe_entity() -> DefinitionFieldSchema {
    DefinitionFieldSchema::new::<ExpressionEntity>("entity", "Entity it is done to.")
  }

  fn describe_optional_entity() -> DefinitionFieldSchema {
    DefinitionFieldSchema::new::<Option<ExpressionEntity>>("entity", "Entity it is done for, if it is for one.")
  }

  /// Returns the fields of each action beside its name, in the order of [`GameActionName::list`].
  fn list_variants() -> &'static [DefinitionSchema] {
    static VARIANTS: LazyLock<Vec<DefinitionSchema>> = LazyLock::new(|| {
      GameActionName::list()
        .iter()
        .map(|action| DefinitionSchema {
          fields: match action.subject {
            GameFunctionSubjectKind::None => None,
            GameFunctionSubjectKind::Entity => Some(GameActionCall::describe_entity()),
            GameFunctionSubjectKind::OptionalEntity => Some(GameActionCall::describe_optional_entity()),
          }
          .into_iter()
          .chain(action.parameters.fields.iter().copied())
          .collect(),
          ..action.parameters.clone()
        })
        .collect()
    });

    &VARIANTS
  }
}

impl DefinitionPart for GameActionCall {
  fn describe() -> &'static DefinitionSchema {
    static SCHEMA: LazyLock<DefinitionSchema> = LazyLock::new(|| {
      let action: DefinitionFieldSchema = GameActionCall::describe_action();

      DefinitionSchema {
        name: "action_call",
        help: "An action, with its parameters as the fields beside its name.",
        fields: vec![action],
        variants: Some(DefinitionVariants {
          field: action.name,
          variants: GameActionName::list()
            .iter()
            .zip(GameActionCall::list_variants())
            .map(|(action, schema)| DefinitionVariant {
              name: action.name,
              schema,
            })
            .collect(),
        }),
      }
    });

    &SCHEMA
  }

  fn read(reader: &mut DefinitionReader<'_>) -> Option<Self> {
    let GameActionName(function): GameActionName = reader.read(&Self::describe_action())?;
    let GameFunctionDeclaration { subject, action, .. } = function;
    let entity: Option<Option<ExpressionEntity>> = match subject {
      GameFunctionSubjectKind::None => Some(None),
      GameFunctionSubjectKind::Entity => reader.read(&Self::describe_entity()).map(Some),
      GameFunctionSubjectKind::OptionalEntity => reader.read(&Self::describe_optional_entity()),
    };
    // Read before a missing entity ends the record, so each issue is reported.
    let read: Option<ReadAction> = action.and_then(|binding| (binding.read)(reader));

    let ReadAction {
      run,
      parameters,
      entry,
      entities,
      emitted,
    } = read?;

    Some(Self {
      text: Arc::from(reader.list_fields().to_string()),
      action: function.name,
      parameters,
      entity: entity?,
      entities,
      run,
      entry,
      emitted,
    })
  }
}

impl DefinitionItem for GameActionCall {
  fn describe_item() -> DefinitionShape {
    DefinitionShape::Part(Self::describe)
  }

  fn describe_list() -> DefinitionShape {
    DefinitionShape::Records(Self::describe)
  }

  fn read_item(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Self> {
    reader.read_part(field)
  }

  fn read_list(reader: &mut DefinitionReader<'_>, field: &DefinitionFieldSchema) -> Option<Vec<Self>> {
    reader.read_parts(field)
  }
}

impl Serialize for GameActionCall {
  /// Writes the text, from which it was read.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&self.text)
  }
}

impl Debug for GameActionCall {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.debug_tuple("GameActionCall").field(&self.text).finish()
  }
}
