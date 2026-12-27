use std::fmt::{self, Debug, Formatter};
use std::sync::LazyLock;

use serde::{Serialize, Serializer};
use xrf_game_definition::{
  DefinitionFieldSchema, DefinitionItem, DefinitionPart, DefinitionReader, DefinitionSchema, DefinitionShape,
  DefinitionVariant, DefinitionVariants,
};
use xrf_game_expression::{ExpressionEntity, ExpressionRole, ExpressionRoles};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_binding::{BoundAction, ReadAction};
use crate::function::action::game_action_name::GameActionName;
use crate::function::declaration::game_function_declaration::GameFunctionDeclaration;
use crate::function::declaration::game_function_subject_kind::GameFunctionSubjectKind;

/// Action as a definition's record writes it: `{ action = set_health, entity = guide, health = 0.5 }`.
///
/// The word of `action` picks the fields beside it: the entity it is asked of, unless it is about the world, and the
/// parameters its function declares.
pub struct GameActionCall {
  /// Fields as written, for tools.
  text: String,
  entity: Option<ExpressionEntity>,
  run: Box<BoundAction>,
  /// Name of the state machine it starts.
  started: Option<String>,
}

impl GameActionCall {
  /// Returns the fields as written, by name.
  pub fn get_text(&self) -> &str {
    &self.text
  }

  /// Returns the name of the state machine it starts, if it starts one.
  pub fn get_started(&self) -> Option<&str> {
    self.started.as_deref()
  }

  /// Returns the role of the entity it is asked of, if it names one by its role.
  pub(crate) fn get_role(&self) -> Option<ExpressionRole> {
    match self.entity {
      Some(ExpressionEntity::Role(role)) => Some(role),
      _ => None,
    }
  }

  /// Runs the action for the entities of `roles`; `false` when its entity is not there or does not take the change.
  pub(crate) fn run(&self, api: &mut GameObjectApi<'_>, roles: &ExpressionRoles) -> bool {
    let entity: Option<ObjectId> = self
      .entity
      .and_then(|entity| entity.find(&api.get_query_context(), roles));

    (self.run)(api, entity)
  }

  fn describe_action() -> DefinitionFieldSchema {
    DefinitionFieldSchema::new::<GameActionName>("action", "What it does.")
  }

  fn describe_entity() -> DefinitionFieldSchema {
    DefinitionFieldSchema::new::<ExpressionEntity>("entity", "Entity it is done to.")
  }

  /// Returns the fields of each action beside its name, in the order of [`GameActionName::list`].
  fn list_variants() -> &'static [DefinitionSchema] {
    static VARIANTS: LazyLock<Vec<DefinitionSchema>> = LazyLock::new(|| {
      GameActionName::list()
        .iter()
        .map(|action| DefinitionSchema {
          fields: (action.subject == GameFunctionSubjectKind::Entity)
            .then(GameActionCall::describe_entity)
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
    };
    // Read before a missing entity ends the record, so each issue is reported.
    let read: Option<ReadAction> = action.and_then(|binding| (binding.read)(reader));

    let ReadAction { run, started } = read?;

    Some(Self {
      text: reader.list_written().join(", "),
      entity: entity?,
      run,
      started,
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
