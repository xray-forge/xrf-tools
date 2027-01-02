use xrf_game_objects::ObjectRegistry;

use crate::names::expression_events::ExpressionEvents;
use crate::names::expression_field::ExpressionField;
use crate::names::expression_functions::ExpressionFunctions;
use crate::names::expression_names::ExpressionNames;
use crate::names::expression_parameter::ExpressionParameter;
use crate::names::expression_type::ExpressionType;
use crate::values::expression_fields::ExpressionFields;

/// Names that a condition or an object may use where it is written.
#[derive(Clone, Copy)]
pub struct ExpressionScope<'a> {
  pub facts: &'a dyn ExpressionNames,
  /// `None` where a condition reads facts alone.
  pub functions: Option<&'a dyn ExpressionFunctions>,
  /// Events that what is read may wait for; `None` where nothing waits for one.
  pub events: Option<&'a dyn ExpressionEvents>,
  /// Fields of the event it is evaluated for.
  pub fields: &'a [ExpressionField],
  /// Whether it runs for a subject of its own, which it names by `param.subject` whatever it waits for.
  pub has_subject: bool,
  /// What it is started with, beside a subject.
  pub parameters: &'a [ExpressionParameter],
  /// Values of `parameters`, or `None` while nothing is started and only their types are known.
  pub values: Option<&'a ExpressionFields>,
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
      parameters: &[],
      values: None,
      objects: None,
    }
  }

  /// Returns the type of the event's field `name`, if the event has it.
  pub fn find_field(&self, name: &str) -> Option<ExpressionType> {
    self
      .fields
      .iter()
      .find(|field| &*field.name == name)
      .map(|field| field.r#type)
  }

  /// Returns the parameter that `text` reads, as `param.price`, if there is one.
  pub fn find_parameter(&self, text: &str) -> Option<&'a ExpressionParameter> {
    self.parameters.iter().find(|parameter| &*parameter.text == text)
  }

  /// Returns the reason `text` reads no parameter here.
  pub(crate) fn describe_missing_parameter(&self, text: &str) -> String {
    if self.parameters.is_empty() {
      return format!(
        "nothing here is started with '{text}': a quest declares what it is under 'parameters', and only a state \
         machine with 'subject = true' has 'param.subject'"
      );
    }

    let declared: Vec<String> = self
      .parameters
      .iter()
      .map(|parameter| format!("'{}'", parameter.text))
      .collect();

    format!("the quest declares no parameter '{text}', only {}", declared.join(", "))
  }

  /// Returns the reason `event.<name>` reads nothing here, where no event with the field `name` is waited for.
  pub(crate) fn describe_missing_field(&self, name: &str) -> String {
    if !self.fields.is_empty() {
      let fields: Vec<String> = self
        .fields
        .iter()
        .map(|field| format!("'event.{}'", field.name))
        .collect();

      return format!(
        "the event waited for does not tell '{name}': it has {}",
        fields.join(", ")
      );
    }

    let events: Vec<String> = self
      .events
      .map(|events| events.list_with_field(name))
      .unwrap_or_default()
      .into_iter()
      .map(|event| format!("'{event}'"))
      .collect();

    match events.as_slice() {
      [] => format!("'event.{name}' is known only to what waits for an event, and none tells '{name}'"),
      _ if name == ExpressionField::SUBJECT => {
        let own: &str = if self.has_subject {
          "; what a state machine runs for is 'param.subject'"
        } else {
          ""
        };

        format!("'event.{name}' is known only to what waits for an event that has one{own}")
      }
      events => format!("'event.{name}' is known only to what waits for {}", events.join(" or ")),
    }
  }
}
