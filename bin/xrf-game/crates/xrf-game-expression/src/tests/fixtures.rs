//! Four facts, one of each type, with values the tests set.

use xrf_game_objects::ObjectId;
use xrf_random::RandomAddress;

use crate::condition::condition::Condition;
use crate::names::expression_fact::ExpressionFact;
use crate::names::expression_names::ExpressionNames;
use crate::names::expression_type::ExpressionType;
use crate::values::expression_context::ExpressionContext;
use crate::values::expression_value::ExpressionValue;
use crate::values::expression_values::ExpressionValues;

pub(crate) struct Names;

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

  fn find_closest_fact(&self, name: &str) -> Option<&str> {
    (name == "robed").then_some("robbed")
  }

  fn find_definition_problem(&self, _: u32, definition: &str) -> Option<String> {
    (definition != "bread").then(|| format!("'{definition}' is no item"))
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
}

impl Values {
  pub(crate) const EMPTY: Self = Self {
    robbed: false,
    open: false,
    brought: 0,
    wanted: None,
    guide: None,
  };

  /// Returns the context of an evaluation over these values that draws by `seed`.
  pub(crate) fn seeded(&self, seed: u64) -> ExpressionContext<'_> {
    ExpressionContext {
      values: self,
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
}

pub(crate) fn read(text: &str) -> Condition {
  Condition::read(text, &Names).expect(text)
}
