use crate::read::patrol::game_patrol_list_row::GamePatrolListRow;

/// Patrols of the actor's level, nearest first, and how many more lie there.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GamePatrolListReport {
  pub(crate) rows: Vec<GamePatrolListRow>,
  pub(crate) more: usize,
}

impl GamePatrolListReport {
  /// Describes one patrol a line, then how many more, or that none lies on the level.
  pub(crate) fn describe(&self) -> Vec<String> {
    if self.rows.is_empty() {
      return vec![String::from("No patrol lies on the actor's level")];
    }

    let names: usize = self.rows.iter().map(|row| row.name.len()).max().unwrap_or_default();
    let mut lines: Vec<String> = self
      .rows
      .iter()
      .map(|row| {
        format!(
          "{:names$}  {:>3} points  {:>6.1} m",
          row.name, row.points, row.distance_m
        )
      })
      .collect();

    if self.more > 0 {
      lines.push(format!("{} more patrols lie on the level", self.more));
    }

    lines
  }
}
