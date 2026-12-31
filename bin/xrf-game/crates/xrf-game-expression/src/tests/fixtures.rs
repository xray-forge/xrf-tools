//! A fact of each type with values the tests set, and three functions: about an entity, with a parameter, and about the
//! world.

use std::sync::LazyLock;

use xrf_game_objects::ObjectId;
use xrf_random::RandomAddress;

use crate::condition::condition::Condition;
use crate::names::expression_argument_error::ExpressionArgumentError;
use crate::names::expression_entity_argument::ExpressionEntityArgument;
use crate::names::expression_fact::ExpressionFact;
use crate::names::expression_function::ExpressionFunction;
use crate::names::expression_functions::ExpressionFunctions;
use crate::names::expression_names::ExpressionNames;
use crate::names::expression_scope::ExpressionScope;
use crate::names::expression_type::ExpressionType;
use crate::operand::expression_role::ExpressionRole;
use crate::values::expression_call::ExpressionCall;
use crate::values::expression_context::ExpressionContext;
use crate::values::expression_role_entity::ExpressionRoleEntity;
use crate::values::expression_value::ExpressionValue;
use crate::values::expression_values::ExpressionValues;

pub(crate) struct Names;

static ROLES: LazyLock<[ExpressionRole; 2]> = LazyLock::new(|| ["subject", "killer"].map(ExpressionRole::new));

/// Returns every fact and function, for a condition with a subject and a killer.
pub(crate) fn scope() -> ExpressionScope<'static> {
  ExpressionScope {
    facts: &Names,
    functions: Some(&Names),
    roles: &*ROLES,
    objects: None,
  }
}

impl Names {
  const FACTS: [(&'static str, ExpressionType); 5] = [
    ("robbed", ExpressionType::Boolean),
    ("open", ExpressionType::Boolean),
    ("brought", ExpressionType::Integer),
    ("wanted", ExpressionType::Definition),
    ("guide", ExpressionType::Entity),
  ];
}

impl ExpressionNames for Names {
  fn find_fact(&self, name: &str) -> Option<ExpressionFact> {
    Self::FACTS
      .iter()
      .zip(0..)
      .find(|((fact, _), _)| *fact == name)
      .map(|((_, r#type), id)| ExpressionFact { id, r#type: *r#type })
  }

  fn is_refused(&self, name: &str) -> bool {
    name == "broken"
  }

  fn find_closest_fact(&self, name: &str) -> Option<&str> {
    match name {
      "robed" => Some("robbed"),
      "gide" => Some("guide"),
      _ => None,
    }
  }

  fn find_definition_problem(&self, _: u32, definition: &str) -> Option<String> {
    (definition != "bread").then(|| format!("'{definition}' is no item"))
  }

  fn find_value_problem(&self, _: &str, _: Option<&str>) -> Option<String> {
    None
  }
}

/// Function of the tests with its parameter.
enum Call {
  Health,
  ItemCount(String),
  IsNight,
  /// Whether the door of an entity, or the only one, is open.
  IsOpen,
}

impl ExpressionFunctions for Names {
  fn find(&self, name: &str) -> Result<ExpressionFunction, String> {
    let (r#type, entity) = match name {
      "health" => (ExpressionType::Number, ExpressionEntityArgument::Required),
      "item_count" => (ExpressionType::Integer, ExpressionEntityArgument::Required),
      "is_night" => (ExpressionType::Boolean, ExpressionEntityArgument::None),
      "is_open" => (
        ExpressionType::Boolean,
        ExpressionEntityArgument::Optional { parameters: 1 },
      ),
      _ => return Err(format!("'{name}' is no function")),
    };

    Ok(ExpressionFunction { r#type, entity })
  }

  fn bind(&self, name: &str, arguments: &[&str]) -> Result<ExpressionCall, Vec<ExpressionArgumentError>> {
    match (name, arguments) {
      ("health", []) => Ok(ExpressionCall::new(Call::Health)),
      ("item_count", ["bread"]) => Ok(ExpressionCall::new(Call::ItemCount(String::from("bread")))),
      ("is_night", []) => Ok(ExpressionCall::new(Call::IsNight)),
      ("is_open", ["door"]) => Ok(ExpressionCall::new(Call::IsOpen)),
      _ => Err(vec![ExpressionArgumentError {
        argument: arguments.len().saturating_sub(1),
        message: String::from("refused"),
      }]),
    }
  }
}

/// Values of the facts of `Names`, in their order.
#[derive(Clone, Copy)]
pub(crate) struct Values {
  pub(crate) robbed: bool,
  pub(crate) open: bool,
  pub(crate) brought: i32,
  pub(crate) wanted: Option<&'static str>,
  pub(crate) guide: Option<ObjectId>,
  pub(crate) killer: Option<ObjectId>,
}

impl Values {
  pub(crate) const EMPTY: Self = Self {
    robbed: false,
    open: false,
    brought: 0,
    wanted: None,
    guide: None,
    killer: None,
  };

  pub(crate) fn get_actor_id() -> ObjectId {
    ObjectId::of_index(0)
  }

  pub(crate) fn get_subject_id() -> ObjectId {
    ObjectId::of_index(1)
  }

  /// Returns the context of an evaluation over these values that draws by `seed`.
  pub(crate) fn seeded(&self, seed: u64) -> ExpressionContext<'_> {
    ExpressionContext {
      values: self,
      roles: [Some(Self::get_subject_id()), self.killer]
        .into_iter()
        .zip(ROLES.iter())
        .filter_map(|(entity, role)| {
          Some(ExpressionRoleEntity {
            role: role.clone(),
            entity: entity?,
          })
        })
        .collect(),
      seed,
      address: RandomAddress::default(),
    }
  }

  pub(crate) fn holds(&self, text: &str) -> bool {
    read(text).holds(&self.seeded(0))
  }
}

impl ExpressionValues for Values {
  fn get(&self, fact: u32) -> Option<ExpressionValue<'_>> {
    match fact {
      0 => Some(ExpressionValue::Boolean(self.robbed)),
      1 => Some(ExpressionValue::Boolean(self.open)),
      2 => Some(ExpressionValue::Integer(self.brought)),
      3 => self.wanted.map(ExpressionValue::Definition),
      _ => self.guide.map(ExpressionValue::Entity),
    }
  }

  fn get_actor(&self) -> Option<ObjectId> {
    Some(Self::get_actor_id())
  }

  /// Gives the actor half of its health and two loaves, the subject full health and nothing, and no other entity any.
  fn call(&self, call: &ExpressionCall, entity: Option<ObjectId>) -> Option<ExpressionValue<'_>> {
    let is_actor: bool = entity == Some(Self::get_actor_id());

    match call.get::<Call>()? {
      Call::IsNight => Some(ExpressionValue::Boolean(self.open)),
      Call::IsOpen => Some(ExpressionValue::Boolean(entity.is_none() || is_actor)),
      _ if !is_actor && entity != Some(Self::get_subject_id()) => None,
      Call::Health => Some(ExpressionValue::Number(if is_actor { 0.5 } else { 1.0 })),
      Call::ItemCount(item) => Some(ExpressionValue::Integer(if is_actor && item == "bread" {
        2
      } else {
        0
      })),
    }
  }
}

pub(crate) fn read(text: &str) -> Condition {
  Condition::read(text, scope()).expect(text)
}
