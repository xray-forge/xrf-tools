use std::ops::{Bound, RangeInclusive};

use serde_json::Value;
use xrf_game_command::{CommandArgument, CommandKind, CommandPresence, CommandRealBounds, CommandRealEnd};
use xrf_game_definition::{
  DefinitionBounds, DefinitionFieldSchema, DefinitionPresence, DefinitionShape, DefinitionValueType,
};

/// Parameter of an action as an argument of its command.
pub(crate) struct GameActionArgument;

impl GameActionArgument {
  /// Kind of a word that the action itself reads: a text, or the name of a definition or an entity.
  pub(crate) const TEXT: CommandKind = CommandKind::Text {
    most: CommandKind::LONGEST_WORD,
  };

  /// Creates the argument for parameter `field`, or `None` for one that no word of a line writes.
  ///
  /// Values under names of their own are a repeated argument, each `name=value`.
  pub(crate) fn create(field: &DefinitionFieldSchema) -> Option<CommandArgument> {
    let value: DefinitionValueType = match field.shape {
      DefinitionShape::Value(value) => value,
      DefinitionShape::NamedValues(_) => {
        return Some(
          CommandArgument::new(
            field.name,
            Self::format_help(field),
            Self::TEXT,
            CommandPresence::Repeated,
          )
          .with_usage("[<name>=<value>...]")
          .into_pairs(),
        );
      }
      _ => return None,
    };
    let kind: CommandKind = Self::find_kind(value, field.bounds)?;
    let presence: CommandPresence = match field.presence {
      DefinitionPresence::Required => CommandPresence::Required,
      DefinitionPresence::Optional | DefinitionPresence::Default(_) => CommandPresence::Optional,
    };
    let is_point: bool = matches!(kind, CommandKind::Point(_));
    let argument: CommandArgument = CommandArgument::new(field.name, Self::format_help(field), kind, presence);

    Some(match (is_point, presence) {
      (false, _) => argument,
      (true, CommandPresence::Required) => argument.with_usage("<x> <y> <z>"),
      (true, _) => argument.with_usage("[<x> <y> <z>]"),
    })
  }

  /// Formats `value` of `argument` as a definition writes it.
  pub(crate) fn format_value(argument: &CommandArgument, value: &Value) -> String {
    match (&argument.kind, value) {
      (CommandKind::Real(bounds), Value::Number(_)) => Self::format_real(*bounds, value),
      (CommandKind::Point(bounds), Value::Array(axes)) => {
        let axes: Vec<String> = axes.iter().map(|axis| Self::format_real(*bounds, axis)).collect();

        axes.join(", ")
      }
      (_, Value::String(word)) => word.clone(),
      (_, value) => value.to_string(),
    }
  }

  /// Splits an item of named values, `subject=7`, into its name and its value.
  ///
  /// # Errors
  ///
  /// Returns the reason `item` does not read.
  pub(crate) fn split_named_value(item: &str) -> Result<(&str, &str), String> {
    item
      .split_once('=')
      .filter(|(name, value)| !name.is_empty() && !value.is_empty())
      .ok_or_else(|| format!("'{item}' does not read: write name=value"))
  }

  fn find_kind(value: DefinitionValueType, bounds: DefinitionBounds) -> Option<CommandKind> {
    match value {
      DefinitionValueType::Number(number) => Some(match number.get_whole_range() {
        Some(range) => Self::create_whole(&range, bounds),
        None => CommandKind::Real(Self::create_real_bounds(bounds)),
      }),
      DefinitionValueType::Vector => Some(CommandKind::Point(Self::create_real_bounds(bounds))),
      DefinitionValueType::Flag => Some(CommandKind::Switch),
      DefinitionValueType::Choice(choices) => Some(CommandKind::Choice {
        values: choices.iter().map(|choice| choice.name).collect::<Vec<&str>>().leak(),
      }),
      DefinitionValueType::Text
      | DefinitionValueType::Reference(_)
      | DefinitionValueType::Entity
      | DefinitionValueType::OpenChoice(_) => Some(Self::TEXT),
      DefinitionValueType::NumberOrChoice { .. } | DefinitionValueType::Condition => None,
    }
  }

  /// Creates the kind of a whole number of `range` within `bounds`.
  #[expect(clippy::cast_possible_truncation, reason = "a bound past the range is held to it")]
  fn create_whole(range: &RangeInclusive<i64>, bounds: DefinitionBounds) -> CommandKind {
    let min: i64 = match bounds.min {
      Bound::Included(min) => min.ceil() as i64,
      Bound::Excluded(min) => (min.floor() as i64).saturating_add(1),
      Bound::Unbounded => *range.start(),
    };
    let max: i64 = match bounds.max {
      Bound::Included(max) => max.floor() as i64,
      Bound::Excluded(max) => (max.ceil() as i64).saturating_sub(1),
      Bound::Unbounded => *range.end(),
    };

    CommandKind::Whole {
      min: min.max(*range.start()),
      max: max.min(*range.end()),
    }
  }

  /// Creates `f32` bounds, each end rounded as a value is, so the bound itself can be given.
  #[expect(clippy::cast_possible_truncation, reason = "an end is rounded as the value is")]
  fn create_real_bounds(bounds: DefinitionBounds) -> CommandRealBounds {
    let round = |end: f64| f64::from(end as f32);
    let create_end = |bound: Bound<f64>| match bound {
      Bound::Included(end) => CommandRealEnd::Closed(round(end)),
      Bound::Excluded(end) => CommandRealEnd::Open(round(end)),
      Bound::Unbounded => CommandRealEnd::Undeclared,
    };

    CommandRealBounds {
      min: create_end(bounds.min),
      max: create_end(bounds.max),
      is_single: true,
    }
  }

  fn format_real(bounds: CommandRealBounds, value: &Value) -> String {
    bounds.format_word(value.as_f64().unwrap_or_default())
  }

  /// Formats the help of `field` with its unit.
  fn format_help(field: &DefinitionFieldSchema) -> &'static str {
    let help: &str = field.help.trim_end_matches('.');

    match field.unit {
      Some(unit) => format!("{help}, in {unit}").leak(),
      None => help,
    }
  }
}
