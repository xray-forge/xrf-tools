use std::borrow::Cow;

use xrf_collections::BTreeSet;
use xrf_ltx::{LtxValue, LtxValueField};

use crate::call::definition_call_parameter::DefinitionCallParameter;

/// Parameters that the call of one word takes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DefinitionCallSignature {
  /// Parameters that a call may give by their place, in order.
  placed: Vec<String>,
  /// Parameters that a call gives by name alone.
  named: BTreeSet<String>,
  /// Parameter that holds every value of a name no parameter has.
  map: Option<String>,
}

impl DefinitionCallSignature {
  /// Creates the signature of `parameters`, in the order declared.
  ///
  /// One that may be left out before one that may not is given by name alone: leaving it out would otherwise move the
  /// places of those after it.
  pub fn new<'a>(parameters: impl IntoIterator<Item = DefinitionCallParameter<'a>>) -> Self {
    let (maps, parameters): (Vec<DefinitionCallParameter<'_>>, Vec<DefinitionCallParameter<'_>>) =
      parameters.into_iter().partition(|parameter| parameter.is_map);
    let required: usize = parameters
      .iter()
      .rposition(|parameter| !parameter.is_optional)
      .map_or(0, |last| last + 1);
    let mut signature: Self = Self {
      map: maps.first().map(|parameter| String::from(parameter.name)),
      ..Self::default()
    };

    for (index, DefinitionCallParameter { name, is_optional, .. }) in parameters.into_iter().enumerate() {
      if is_optional && index < required {
        signature.named.insert(String::from(name));
      } else {
        signature.placed.push(String::from(name));
      }
    }

    signature
  }

  /// Returns the fields that `arguments` of a call of `word` give, in the order written.
  ///
  /// # Errors
  ///
  /// Returns the reason an argument has no parameter, phrased with the field that holds the call as its subject.
  pub(crate) fn read(&self, word: &str, arguments: &[LtxValue]) -> Result<Vec<LtxValueField>, String> {
    let mut fields: Vec<LtxValueField> = Vec::with_capacity(arguments.len());
    let mut is_naming: bool = false;

    for (index, argument) in arguments.iter().enumerate() {
      let (name, value): (String, LtxValue) = match argument {
        LtxValue::Text(text) => match Self::split_name(text) {
          Some((name, value)) => {
            is_naming = true;

            (self.find_path(name), Self::read_argument(value))
          }
          None if is_naming => {
            return Err(format!(
              "gives '{text}' to '{word}' after a value with a name: write those without one first"
            ));
          }
          None => match self.placed.get(index) {
            Some(name) => (name.clone(), Self::read_argument(text)),
            None => return Err(self.describe_excess(word, text)),
          },
        },
        value => {
          return Err(format!(
            "gives '{value}' to '{word}', which takes a list in parentheses"
          ));
        }
      };

      if fields.iter().any(|field| field.name == name) {
        return Err(format!("gives '{name}' to '{word}' twice"));
      }

      fields.push(LtxValueField { name, value });
    }

    Ok(fields)
  }

  /// Returns the fields that the `arguments` with a name give, where the parameters are unknown.
  pub(crate) fn list_named(arguments: &[LtxValue]) -> impl Iterator<Item = LtxValueField> {
    arguments.iter().filter_map(|argument| match argument {
      LtxValue::Text(text) => Self::split_name(text).map(|(name, value)| LtxValueField {
        name: String::from(name),
        value: Self::read_argument(value),
      }),
      LtxValue::List(_) | LtxValue::Record(_) => None,
    })
  }

  /// Writes the call of `word` that gives `fields`, those by place first.
  pub(crate) fn write(&self, word: &str, fields: &[(&str, &LtxValue)]) -> String {
    let find = |name: &str| fields.iter().find(|(path, _)| *path == name);
    let placed: Vec<&(&str, &LtxValue)> = self.placed.iter().map_while(|name| find(name)).collect();
    let named = fields
      .iter()
      .filter(|field| !placed.contains(field))
      .map(|(path, value)| {
        let name: &str = match &self.map {
          Some(map) => path
            .strip_prefix(map.as_str())
            .and_then(|name| name.strip_prefix('.'))
            .unwrap_or(path),
          None => path,
        };

        format!("{name} = {}", Self::write_argument(value))
      });
    let arguments: Vec<String> = placed
      .iter()
      .map(|(_, value)| Self::write_argument(value))
      .chain(named)
      .collect();

    format!("{word}({})", arguments.join(", "))
  }

  /// Describes the call of `word` for a person: `start(machine, state, entity = …)`.
  pub(crate) fn describe(&self, word: &str) -> String {
    let named = self.named.iter().map(|name| format!("{name} = …"));
    let map = self.map.iter().map(|_| String::from("name = …"));
    let parameters: Vec<String> = self.placed.iter().cloned().chain(named).chain(map).collect();

    format!("{word}({})", parameters.join(", "))
  }

  /// Returns the path of the field that a value called `name` sets. A name that no parameter has stays as it is, for
  /// the check of the fields to report with the closest.
  fn find_path(&self, name: &str) -> String {
    match &self.map {
      Some(map) if !self.named.contains(name) && !self.placed.iter().any(|placed| placed == name) => {
        format!("{map}.{name}")
      }
      _ => String::from(name),
    }
  }

  fn describe_excess(&self, word: &str, text: &str) -> String {
    match self.placed.as_slice() {
      [] => format!("gives '{text}' to '{word}', which takes no value without a name"),
      placed => format!(
        "gives '{text}' to '{word}', which takes no more without a name than '{}'",
        placed.join(", ")
      ),
    }
  }

  /// Splits `name = value`, or returns `None` for a value without a name.
  fn split_name(text: &str) -> Option<(&str, &str)> {
    let (name, value) = text.split_once('=')?;
    let name: &str = name.trim_end();
    let is_name: bool = !name.is_empty()
      && name
        .bytes()
        .all(|it| it.is_ascii_alphanumeric() || matches!(it, b'_' | b'.'));

    (is_name && !value.starts_with('=')).then(|| (name, value.trim_start()))
  }

  /// Returns the value of an argument: a list for several in parentheses of their own, such as a position.
  fn read_argument(text: &str) -> LtxValue {
    let items: Option<Vec<LtxValue>> = text
      .strip_prefix('(')
      .and_then(|text| text.strip_suffix(')'))
      .and_then(|text| LtxValue::Text(String::from(text)).to_items().ok().map(Cow::into_owned))
      .filter(|items| items.len() > 1);

    items.map_or_else(|| LtxValue::Text(String::from(text)), LtxValue::List)
  }

  fn write_argument(value: &LtxValue) -> String {
    match value {
      LtxValue::Text(text) => match value.to_items() {
        Ok(items) if items.len() > 1 => format!("({text})"),
        _ => text.clone(),
      },
      LtxValue::List(items) => {
        let items: Vec<String> = items.iter().map(ToString::to_string).collect();

        format!("({})", items.join(", "))
      }
      LtxValue::Record(_) => value.to_string(),
    }
  }
}
