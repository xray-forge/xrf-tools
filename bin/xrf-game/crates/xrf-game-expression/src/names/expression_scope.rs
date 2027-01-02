use xrf_game_objects::ObjectRegistry;

use crate::names::expression_events::ExpressionEvents;
use crate::names::expression_field::ExpressionField;
use crate::names::expression_functions::ExpressionFunctions;
use crate::names::expression_names::ExpressionNames;
use crate::names::expression_type::ExpressionType;

/// Names that a condition or an entity may use where it is written.
#[derive(Clone, Copy)]
pub struct ExpressionScope<'a> {
  pub facts: &'a dyn ExpressionNames,
  /// `None` where a condition reads facts alone.
  pub functions: Option<&'a dyn ExpressionFunctions>,
  /// Events that what is read may wait for; `None` where nothing waits for one.
  pub events: Option<&'a dyn ExpressionEvents>,
  /// Fields of the event it is evaluated for, which hide the facts of their names.
  pub fields: &'a [ExpressionField],
  /// Whether it runs for a subject of its own, which it may name whatever it waits for.
  pub has_subject: bool,
  /// Objects that a text may name by raw id; `None` for a definition's, which outlives the game an id belongs to.
  pub objects: Option<&'a ObjectRegistry>,
}

impl<'a> ExpressionScope<'a> {
  /// Creates the scope of a condition that reads `facts` alone.
  pub fn of_facts(facts: &'a dyn ExpressionNames) -> Self {
    Self {
      facts,
      functions: None,
      events: None,
      fields: &[],
      has_subject: false,
      objects: None,
    }
  }

  /// Returns the type of the field `name`, if a condition may name it.
  pub fn find_field(&self, name: &str) -> Option<ExpressionType> {
    self
      .fields
      .iter()
      .find(|field| &*field.name == name)
      .map(|field| field.r#type)
      .or_else(|| (self.has_subject && name == ExpressionField::SUBJECT).then_some(ExpressionType::Entity))
  }

  /// Returns the reason `name` is not known here though events have a field of that name, if any do.
  pub(crate) fn describe_elsewhere(&self, name: &str) -> Option<String> {
    let events: Vec<String> = self
      .events?
      .list_with_field(name)
      .into_iter()
      .map(|event| format!("'{event}'"))
      .collect();

    if events.is_empty() {
      return None;
    }

    Some(if name == ExpressionField::SUBJECT {
      format!("'{name}' is known only to what waits for an event that has one")
    } else {
      format!("'{name}' is known only to what waits for {}", events.join(" or "))
    })
  }
}
