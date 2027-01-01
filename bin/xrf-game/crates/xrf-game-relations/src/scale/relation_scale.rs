use std::cmp::Ordering;

use serde::Serialize;
use xrf_game_definition::DefinitionLoader;

use crate::scale::relation_level::RelationLevel;
use crate::scale::relation_scale_definition::RelationScaleDefinition;

/// Levels of relations between definitions of one kind.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub(crate) struct RelationScale {
  /// Levels from the lowest up.
  levels: Vec<RelationLevel>,
}

impl RelationScale {
  /// Creates the scale of `definition`, which `loader` read as `name`.
  ///
  /// It is a failure to have no levels, two that begin at one number, none or several without `from`, or one with a
  /// worse attitude than the level below it.
  pub(crate) fn read(loader: &mut DefinitionLoader, name: &str, definition: RelationScaleDefinition) -> Self {
    let mut levels: Vec<RelationLevel> = definition
      .levels
      .into_iter()
      .map(|(name, level)| RelationLevel {
        name,
        from: level.from,
        attitude: level.attitude,
      })
      .collect();

    // The lowest has no `from`, which sorts before any.
    levels.sort_by(|first, second| first.from.partial_cmp(&second.from).unwrap_or(Ordering::Equal));

    if levels.is_empty() {
      loader.push_failure::<RelationScaleDefinition>(name, "levels", "has none: give it at least one");
    }

    if let Some(lowest) = levels.first()
      && lowest.from.is_some()
    {
      loader.push_failure::<RelationScaleDefinition>(
        name,
        &format!("levels.{}.from", lowest.name),
        "begins the lowest level, which takes every number below the next: leave it out",
      );
    }

    for (lower, higher) in levels.iter().zip(levels.iter().skip(1)) {
      if lower.from == higher.from {
        loader.push_failure::<RelationScaleDefinition>(
          name,
          &format!("levels.{}", higher.name),
          format!(
            "begins where 'levels.{}' does: give each level a 'from' of its own, and the lowest none",
            lower.name
          ),
        );
      } else if higher.attitude < lower.attitude {
        loader.push_failure::<RelationScaleDefinition>(
          name,
          &format!("levels.{}.attitude", higher.name),
          format!(
            "is worse than that of 'levels.{}' below it: a higher number is never less friendly",
            lower.name
          ),
        );
      }
    }

    Self { levels }
  }

  /// Returns the level of `value`, or `None` for a scale without levels.
  pub(crate) fn get_level(&self, value: f32) -> Option<&RelationLevel> {
    self
      .levels
      .iter()
      .rfind(|level| level.from.is_none_or(|from| value >= from))
  }
}
