//! A fact of each type with values the tests set, and three functions: about an object, with a parameter, and about the
//! world.

use std::sync::{Arc, LazyLock};

use xrf_game_objects::ObjectId;
use xrf_random::RandomAddress;

use crate::condition::condition::Condition;
use crate::names::expression_argument_error::ExpressionArgumentError;
use crate::names::expression_events::ExpressionEvents;
use crate::names::expression_fact::ExpressionFact;
use crate::names::expression_field::ExpressionField;
use crate::names::expression_function::ExpressionFunction;
use crate::names::expression_functions::ExpressionFunctions;
use crate::names::expression_names::ExpressionNames;
use crate::names::expression_object_argument::ExpressionObjectArgument;
use crate::names::expression_scope::ExpressionScope;
use crate::names::expression_type::ExpressionType;
use crate::values::expression_call::ExpressionCall;
use crate::values::expression_context::ExpressionContext;
use crate::values::expression_field_entry::ExpressionFieldEntry;
use crate::values::expression_field_value::ExpressionFieldValue;
use crate::values::expression_value::ExpressionValue;
use crate::values::expression_values::ExpressionValues;

pub(crate) struct Names;

static FIELDS: LazyLock<[ExpressionField; 5]> = LazyLock::new(|| {
  [
    ExpressionField::new("subject", ExpressionType::Object),
    ExpressionField::optional("killer", ExpressionType::Object),
    ExpressionField::new("strength", ExpressionType::Number),
    ExpressionField::new("loud", ExpressionType::Boolean),
    ExpressionField::new("bone", ExpressionType::Text),
  ]
});

/// Returns every fact and function, for a condition on the event `death`.
pub(crate) fn scope() -> ExpressionScope<'static> {
  ExpressionScope {
    functions: Some(&Names),
    events: Some(&Names),
    fields: &*FIELDS,
    ..ExpressionScope::of_facts(&Names)
  }
}

impl Names {
  const FACTS: [(&'static str, ExpressionType); 5] = [
    ("robbed", ExpressionType::Boolean),
    ("open", ExpressionType::Boolean),
    ("brought", ExpressionType::Integer),
    ("wanted", ExpressionType::Definition),
    ("guide", ExpressionType::Object),
  ];
}

impl ExpressionEvents for Names {
  fn find_fields(&self, name: &str) -> Option<&[ExpressionField]> {
    (name == "death").then_some(&*FIELDS)
  }

  fn list_with_field(&self, field: &str) -> Vec<&str> {
    let has_field: bool = FIELDS.iter().any(|other| &*other.name == field);

    has_field.then_some("death").into_iter().collect()
  }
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

  fn find_definition_problem(&self, _: &str, definition: &str) -> Option<String> {
    (definition != "bread").then(|| format!("'{definition}' is no item"))
  }

  fn find_definition_kind(&self, _: u32) -> Option<&str> {
    Some("item")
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
  /// Whether the door of an object, or the only one, is open.
  IsOpen,
}

impl ExpressionFunctions for Names {
  fn find(&self, name: &str) -> Result<ExpressionFunction, String> {
    let (r#type, object) = match name {
      "health" => (ExpressionType::Number, ExpressionObjectArgument::Required),
      "item_count" => (ExpressionType::Integer, ExpressionObjectArgument::Required),
      "is_night" => (ExpressionType::Boolean, ExpressionObjectArgument::None),
      "is_open" => (
        ExpressionType::Boolean,
        ExpressionObjectArgument::Optional { parameters: 1 },
      ),
      _ => return Err(format!("'{name}' is no function")),
    };

    Ok(ExpressionFunction { r#type, object })
  }

  fn bind(
    &self,
    name: &str,
    arguments: &[&str],
    _: ExpressionScope<'_>,
  ) -> Result<ExpressionCall, Vec<ExpressionArgumentError>> {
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
      fields: [
        Some(ExpressionFieldValue::Object(Self::get_subject_id())),
        self.killer.map(ExpressionFieldValue::Object),
        Some(ExpressionFieldValue::Number(0.75)),
        Some(ExpressionFieldValue::Boolean(true)),
        Some(ExpressionFieldValue::Text(Arc::from("head"))),
      ]
      .into_iter()
      .zip(FIELDS.iter())
      .filter_map(|(value, field)| {
        Some(ExpressionFieldEntry {
          field: Arc::clone(&field.name),
          value: value?,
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
      _ => self.guide.map(ExpressionValue::Object),
    }
  }

  fn get_actor(&self) -> Option<ObjectId> {
    Some(Self::get_actor_id())
  }

  fn find_object(&self, name: &str) -> Option<ObjectId> {
    (name == "zat_guide").then(Self::get_subject_id)
  }

  /// Gives the actor half of its health and two loaves, the subject full health and nothing, and no other object any.
  fn call(&self, call: &ExpressionCall, object: Option<ObjectId>) -> Option<ExpressionValue<'_>> {
    let is_actor: bool = object == Some(Self::get_actor_id());

    match call.get::<Call>()? {
      Call::IsNight => Some(ExpressionValue::Boolean(self.open)),
      Call::IsOpen => Some(ExpressionValue::Boolean(object.is_none() || is_actor)),
      _ if !is_actor && object != Some(Self::get_subject_id()) => None,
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
