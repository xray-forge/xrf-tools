use crate::read::relations::game_mutual_relation::GameMutualRelation;
use crate::read::relations::game_relation_reading::GameRelationReading;

/// Relations of one definition.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum GameDefinitionRelationReport {
  /// With itself, then with every other definition of its kind, by name.
  Every {
    name: String,
    pairs: Vec<GameMutualRelation>,
  },
  /// With one alone.
  One { name: String, pair: GameMutualRelation },
}

impl GameDefinitionRelationReport {
  /// Describes the relations: a line a pair, or a line a way for one pair, with what decides it.
  pub(crate) fn describe(&self) -> Vec<String> {
    match self {
      Self::Every { name, pairs } => Self::describe_every(name, pairs),
      Self::One { name, pair } => Self::describe_one(name, pair),
    }
  }

  fn describe_every(name: &str, pairs: &[GameMutualRelation]) -> Vec<String> {
    let rows: Vec<[String; 3]> = std::iter::once([
      String::new(),
      format!("{name} regards it"),
      format!("it regards {name}"),
    ])
    .chain(pairs.iter().map(|pair| {
      [
        pair.other.clone(),
        Self::describe_cell(&pair.to_other),
        Self::describe_cell(&pair.from_other),
      ]
    }))
    .collect();
    let [names, cells] = [0, 1].map(|column| {
      rows
        .iter()
        .map(|row| row[column].chars().count())
        .max()
        .unwrap_or_default()
    });

    rows
      .iter()
      .map(|[other, to_other, from_other]| format!("{other:names$}  {to_other:cells$}  {from_other}"))
      .collect()
  }

  fn describe_one(name: &str, pair: &GameMutualRelation) -> Vec<String> {
    let GameMutualRelation {
      other,
      to_other,
      from_other,
    } = pair;
    let describe = |holder: &str, target: &str, reading: &GameRelationReading| {
      format!("{holder} regards {target}: {reading}, {}", reading.describe_source())
    };
    let mut lines: Vec<String> = vec![describe(name, other, to_other)];

    if name != other {
      lines.push(describe(other, name, from_other));
    }

    lines
  }

  /// Describes a relation in a table, saying when a default decides it.
  fn describe_cell(reading: &GameRelationReading) -> String {
    if reading.is_default {
      format!("{reading}, by default")
    } else {
      reading.to_string()
    }
  }
}
