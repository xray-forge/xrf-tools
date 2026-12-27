use std::time::Duration;

use xrf_game_archive::StateKeySpace;
use xrf_game_expression::{ExpressionRole, ExpressionRoles};
use xrf_game_facts::FactDefinitions;
use xrf_game_script::{RuleCause, RuleTrigger};

/// Texts by which the console names what wakes a rule.
pub(crate) struct GameRuleText;

impl GameRuleText {
  /// Describes `trigger`, whose facts `facts` declares: `when robbed or opened changes`.
  pub(crate) fn describe_trigger(trigger: &RuleTrigger, facts: &FactDefinitions) -> String {
    match trigger {
      RuleTrigger::Facts(numbers) => {
        let names: Vec<&str> = numbers.iter().filter_map(|fact| facts.find_key(*fact)).collect();

        format!("when {} changes", names.join(" or "))
      }
      RuleTrigger::Interval(interval) => format!("every {} s", Self::round_seconds(*interval)),
      RuleTrigger::Event(event) => format!("at each {}", event.get_name()),
    }
  }

  /// Describes `cause`, whose fact `facts` declares: `robbed changed`.
  pub(crate) fn describe_cause(cause: RuleCause, facts: &FactDefinitions) -> String {
    match cause {
      RuleCause::Start => String::from("new to the game"),
      RuleCause::Fact(fact) => match facts.get(fact) {
        Some(declared) => format!("{} changed", declared.name),
        None => String::from("a fact changed"),
      },
      RuleCause::Interval => String::from("its time came"),
      RuleCause::Event(event) => String::from(event.get_name()),
    }
  }

  /// Describes the entities an event concerns, to follow its cause: ` of 7327, killer 7311`. Empty without any.
  pub(crate) fn describe_roles(roles: &ExpressionRoles) -> String {
    roles
      .iter()
      .map(|(role, entity)| match role {
        ExpressionRole::Subject => format!(" of {entity}"),
        ExpressionRole::Killer | ExpressionRole::Attacker => format!(", {} {entity}", role.get_name()),
      })
      .collect()
  }

  /// Returns `interval` in seconds to the millisecond, without the rest an `f32` adds.
  fn round_seconds(interval: Duration) -> f64 {
    (interval.as_secs_f64() * 1_000.0).round() / 1_000.0
  }
}
