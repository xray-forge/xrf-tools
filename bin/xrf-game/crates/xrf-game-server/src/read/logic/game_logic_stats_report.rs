use xrf_game_script::LogicStats;

/// Work of the world's logic since the game's start or load.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameLogicStatsReport {
  /// Counts of every rule and transition, also of those not asked for.
  pub(crate) total: LogicStats,
  /// Those asked for that were triggered, the most evaluated first.
  pub(crate) rows: Vec<(String, LogicStats)>,
  /// Number of those asked for and not listed.
  pub(crate) more: usize,
}

impl GameLogicStatsReport {
  /// Describes the total in a line, then one rule or transition per line, then the number not listed.
  pub(crate) fn describe(&self) -> Vec<String> {
    let names: usize = self
      .rows
      .iter()
      .map(|(name, _)| name.chars().count())
      .max()
      .unwrap_or_default();
    let mut lines: Vec<String> = vec![format!("Since the start or load: {}", self.total)];

    lines.extend(self.rows.iter().map(|(name, stats)| format!("{name:names$}  {stats}")));

    if self.more > 0 {
      lines.push(format!("{} more", self.more));
    }

    lines
  }
}
