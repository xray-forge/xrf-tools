use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_definition::{DefinitionFieldIssue, DefinitionLoader, DefinitionTemplate, DefinitionValue};
use xrf_game_expression::{
  ExpressionFieldEntry, ExpressionFieldValue, ExpressionFields, ExpressionParameter, ExpressionScope, ExpressionType,
};
use xrf_game_facts::FactDefinitions;
use xrf_game_objects::ObjectId;
use xrf_text::EditDistance;

use crate::event::declaration::event_definitions::EventDefinitions;
use crate::function::expression::game_expression_functions::GameExpressionFunctions;
use crate::function::world::declared_value::DeclaredValue;
use crate::logic::quest::quest_ending::QuestEnding;
use crate::logic::quest::quest_states::QuestStates;
use crate::logic::quest::written::quest_definition::QuestDefinition;
use crate::logic::quest::written::quest_parameter_type::QuestParameterType;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;

/// Quest with parameters as it is written, read anew with the values of each that is started.
#[derive(Debug)]
pub struct QuestTemplate {
  written: DefinitionTemplate,
  /// What it is started with, by name.
  pub parameters: Vec<ExpressionParameter>,
}

impl QuestTemplate {
  /// Reason that a parameter which needs a value is given none.
  pub(crate) const NO_VALUE: &'static str = "it is none now, or gone from the game";

  /// Names that a parameter may not have: the word for what a state machine runs for, and the first parameter of the
  /// action that starts a quest.
  const RESERVED: [&'static str; 2] = ["subject", "quest"];

  /// Returns the quest `name` of `loader` as it is written, or `None` for one without parameters. A parameter whose
  /// type does not read is left out, and reported as the quest is read.
  pub(crate) fn find(loader: &DefinitionLoader, name: &str) -> Option<Self> {
    let written: DefinitionTemplate = loader.find_template::<QuestDefinition>(name)?;
    let mut given = written.list_texts("parameters").peekable();

    given.peek()?;

    let parameters: Vec<ExpressionParameter> = given
      .filter_map(|(name, text)| Some(QuestParameterType::parse(text).ok()?.to_parameter(name)))
      .collect();

    Some(Self { written, parameters })
  }

  /// Returns the parameter that the first of `fields` under `path` reads, as it is written: `param.time`.
  pub fn find_read(&self, path: &str, fields: &[&str]) -> Option<&str> {
    self
      .written
      .list_texts(path)
      .find(|(field, text)| fields.contains(field) && ExpressionParameter::find_name(text).is_some())
      .map(|(_, text)| text)
  }

  /// Returns the rewards as they are written that `transition` of this `quest` pays: `money = param.price`.
  pub fn list_rewards(&self, quest: &DeclaredStateMachine, transition: &DeclaredTransition) -> Vec<String> {
    let path: String = if transition.rewards.is_some() {
      format!("{}.rewards", transition.get_path(quest.form))
    } else if transition.to == QuestEnding::Done.get_state() {
      String::from("rewards")
    } else {
      return Vec::new();
    };

    self
      .written
      .list_texts(&path)
      .map(|(field, text)| format!("{field} = {text}"))
      .collect()
  }

  /// Returns what is wrong with its parameters and with the `quest` that they shape, each with the path of the field.
  /// Every quest started has the same transitions in the same order, and starts at once or not at all.
  pub(crate) fn list_problems(
    &self,
    quest: &DeclaredStateMachine,
    is_kind: impl Fn(&str) -> bool,
  ) -> Vec<(String, String)> {
    let mut problems: Vec<(String, String)> = Vec::new();

    for parameter in &self.parameters {
      let name: &str = parameter.get_name();
      let problem: String = match &parameter.kind {
        _ if Self::RESERVED.contains(&name) => {
          format!("'{name}' is a name that logic uses itself: name the parameter otherwise")
        }
        Some(kind) if !is_kind(kind) => format!("'{kind}' is no kind of definition"),
        _ => continue,
      };

      problems.push((format!("parameters.{name}"), problem));
    }

    for path in self
      .written
      .list_paths(|text| ExpressionParameter::find_name(text).is_some())
      .filter(|path| {
        let mut parts = path.rsplit('.');

        parts.next() == Some("priority") && matches!(parts.nth(1), Some("transitions" | "starts"))
      })
    {
      problems.push((
        String::from(path),
        String::from(
          "says which transition is taken first, which is the same for all that are started: write a number",
        ),
      ));
    }

    for start in quest
      .transitions
      .iter()
      .filter(|transition| transition.from.as_ref() == Some(&quest.initial))
    {
      if start.trigger != TransitionTrigger::Condition {
        problems.push((
          start.get_path(quest.form),
          String::from("waits, and a quest with parameters starts at once or not at all: write an 'if' alone"),
        ));
      }
    }

    problems
  }

  /// Returns the reason that an action which gives `values` cannot start the `quest`, as far as they are known without
  /// playing. `scope` is what definitions may name.
  pub(crate) fn find_call_problem(
    &self,
    quest: &str,
    values: &BTreeMap<String, DeclaredValue>,
    scope: ExpressionScope<'_>,
  ) -> Option<String> {
    self
      .find_name_problem(quest, &values.keys().map(String::as_str).collect::<Vec<&str>>())
      .or_else(|| {
        self.parameters.iter().find_map(|parameter| {
          let value: &DeclaredValue = values.get(parameter.get_name())?;
          let problem: String = Self::find_value_problem(parameter, value, scope)?;

          Some(format!(
            "cannot give '{}' of the quest '{quest}': {problem}",
            parameter.get_name()
          ))
        })
      })
  }

  /// Returns `given`, values by the names of the parameters, as what the `quest` started with them reads, without the
  /// optional objects that `is_there` says are gone.
  ///
  /// # Errors
  ///
  /// Returns the reason for a name it does not have, a value of another type, a definition that is not declared, and a
  /// required parameter that is left out or whose object is gone.
  pub(crate) fn check_values(
    &self,
    quest: &str,
    given: &ExpressionFields,
    facts: &FactDefinitions,
    is_there: impl Fn(ObjectId) -> bool,
  ) -> Result<ExpressionFields, String> {
    if let Some(problem) =
      self.find_name_problem(quest, &given.iter().map(|entry| &*entry.field).collect::<Vec<&str>>())
    {
      return Err(problem);
    }

    let mut values: Vec<ExpressionFieldEntry> = Vec::with_capacity(self.parameters.len());

    for parameter in &self.parameters {
      let value: Option<&ExpressionFieldValue> = given
        .get(parameter.get_name())
        .filter(|value| !matches!(value, ExpressionFieldValue::Object(object) if !is_there(*object)));
      let problem: Option<String> = match value {
        Some(value) => Self::find_type_problem(parameter, value, facts),
        None => (!parameter.is_optional).then(|| String::from(Self::NO_VALUE)),
      };

      if let Some(problem) = problem {
        return Err(format!("cannot give '{}': {problem}", parameter.get_name()));
      }

      values.extend(value.map(|value| ExpressionFieldEntry {
        field: Arc::clone(&parameter.text),
        value: value.clone(),
      }));
    }

    Ok(values.into_iter().collect())
  }

  /// Returns the quest `name` as one started with `values`, as [`check_values`](Self::check_values) returned them, or
  /// as a save kept them.
  ///
  /// # Errors
  ///
  /// Returns the first reason that it does not read with them.
  pub(crate) fn create(
    &self,
    name: &str,
    values: &ExpressionFields,
    facts: &FactDefinitions,
    events: &EventDefinitions,
  ) -> Result<DeclaredStateMachine, String> {
    for parameter in &self.parameters {
      let problem: Option<String> = match values.get(&parameter.text) {
        Some(value) => Self::find_type_problem(parameter, value, facts),
        None => (!parameter.is_optional).then(|| String::from("it has no value")),
      };

      if let Some(problem) = problem {
        return Err(format!("parameter '{}': {problem}", parameter.get_name()));
      }
    }

    let functions: GameExpressionFunctions<'_> = GameExpressionFunctions::new(facts.get_definition_names());
    let scope: ExpressionScope<'_> = ExpressionScope {
      functions: Some(&functions),
      events: Some(events),
      parameters: &self.parameters,
      values: Some(values),
      ..ExpressionScope::of_facts(facts)
    };

    self
      .written
      .read_in::<QuestDefinition>(facts.get_definition_names(), scope)
      .and_then(|definition| QuestStates::create_quest(name, definition, scope, facts, None))
      .map_err(|issues| {
        issues
          .first()
          .map(|DefinitionFieldIssue { path, message }| format!("{path}: {message}"))
          .unwrap_or_default()
      })
  }

  /// Returns the reason that `names` are not what the `quest` is started with, if they are not.
  fn find_name_problem(&self, quest: &str, names: &[&str]) -> Option<String> {
    let list = || self.parameters.iter().map(ExpressionParameter::get_name);

    if let Some(unknown) = names.iter().find(|name| !list().any(|declared| declared == **name)) {
      return Some(match EditDistance::find_closest(unknown, list()) {
        Some(closest) => format!("the quest '{quest}' takes no '{unknown}'; did you mean '{closest}'?"),
        None => format!(
          "the quest '{quest}' takes no '{unknown}', only '{}'",
          list().collect::<Vec<&str>>().join("', '")
        ),
      });
    }

    self
      .parameters
      .iter()
      .find(|parameter| !parameter.is_optional && !names.contains(&parameter.get_name()))
      .map(|missing| {
        format!(
          "the quest '{quest}' needs '{}' ({})",
          missing.get_name(),
          missing.describe_type()
        )
      })
  }

  /// Returns the reason that `parameter` does not take the written `value`, if it does not.
  fn find_value_problem(
    parameter: &ExpressionParameter,
    value: &DeclaredValue,
    scope: ExpressionScope<'_>,
  ) -> Option<String> {
    if value.is_none() && parameter.r#type != ExpressionType::Text {
      return (!parameter.is_optional).then(|| {
        format!(
          "'none' is no value of the type '{}': declare it with '?'",
          parameter.describe_type()
        )
      });
    }

    value.find_problem(parameter.r#type, scope).or_else(|| {
      let kind: &str = parameter.kind.as_deref()?;

      match &value.read {
        Some(_) if value.kind.as_deref() != Some(kind) => Some(format!(
          "'{}' names definitions of another kind than '{kind}'",
          value.text
        )),
        Some(_) => None,
        None => scope.facts.find_definition_problem(kind, &value.text),
      }
    })
  }

  /// Returns the reason that `parameter` does not take `value`, if it does not.
  fn find_type_problem(
    parameter: &ExpressionParameter,
    value: &ExpressionFieldValue,
    facts: &FactDefinitions,
  ) -> Option<String> {
    if value.get_type() != parameter.r#type {
      return Some(format!(
        "{value} is of the type '{}', not '{}'",
        value.get_type().get_name(),
        parameter.describe_type()
      ));
    }

    if matches!(value, ExpressionFieldValue::Number(number) if !number.is_finite()) {
      return Some(format!("{value} is no finite number"));
    }

    match (value, &parameter.kind) {
      (ExpressionFieldValue::Definition(name), Some(kind)) => ExpressionScope::of_facts(facts)
        .facts
        .find_definition_problem(kind, name),
      _ => None,
    }
  }
}
