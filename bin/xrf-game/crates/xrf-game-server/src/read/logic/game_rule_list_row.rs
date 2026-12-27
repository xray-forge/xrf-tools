/// Rule of the world, as `logic rules` shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameRuleListRow {
  pub(crate) name: String,
  /// What wakes it.
  pub(crate) trigger: String,
  /// Condition as written.
  pub(crate) condition: Option<String>,
  pub(crate) is_once: bool,
  /// Whether it runs once and has run.
  pub(crate) is_spent: bool,
  /// Tick of its latest firing the trace keeps.
  pub(crate) last_tick: Option<u64>,
}

impl GameRuleListRow {
  /// Describes the rule after its name: `when robbed changes, if robbed; once, spent; fired at tick 12`.
  pub(crate) fn describe(&self) -> String {
    let mut text: String = self.trigger.clone();

    if let Some(condition) = &self.condition {
      text.push_str(&format!(", if {condition}"));
    }

    match (self.is_once, self.is_spent) {
      (true, true) => text.push_str("; once, spent"),
      (true, false) => text.push_str("; once"),
      (false, _) => {}
    }

    if let Some(tick) = self.last_tick {
      text.push_str(&format!("; fired at tick {tick}"));
    }

    text
  }
}
