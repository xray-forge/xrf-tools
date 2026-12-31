use std::ops::{Bound, RangeInclusive};

use serde_json::Value;
use xrf_game_command::{CommandArgument, CommandKind, CommandPresence, CommandRealBounds, CommandRealEnd};
use xrf_game_definition::{
  DefinitionBounds, DefinitionFieldSchema, DefinitionPresence, DefinitionShape, DefinitionValueType,
};

/// Parameter of an action as an argument of its command.
pub(crate) struct GameActionArgument;

impl GameActionArgument {
  /// Creates the argument for parameter `field`, or `None` for one that no word of a line writes.
  pub(crate) fn create(field: &DefinitionFieldSchema) -> Option<CommandArgument> {
    let kind: CommandKind = Self::find_kind(field)?;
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

  fn find_kind(field: &DefinitionFieldSchema) -> Option<CommandKind> {
    let DefinitionShape::Value(value) = field.shape else {
      return None;
    };

    match value {
      DefinitionValueType::Number(number) => Some(match number.get_whole_range() {
        Some(range) => Self::create_whole(&range, field.bounds),
        None => CommandKind::Real(Self::create_real_bounds(field.bounds)),
      }),
      DefinitionValueType::Vector => Some(CommandKind::Point(Self::create_real_bounds(field.bounds))),
      DefinitionValueType::Flag => Some(CommandKind::Switch),
      DefinitionValueType::Choice(choices) => Some(CommandKind::Choice {
        values: choices.iter().map(|choice| choice.name).collect::<Vec<&str>>().leak(),
      }),
      DefinitionValueType::Text
      | DefinitionValueType::OpenChoice(_)
      | DefinitionValueType::NumberOrChoice { .. }
      | DefinitionValueType::Reference(_)
      | DefinitionValueType::Condition
      | DefinitionValueType::Entity => None,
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
